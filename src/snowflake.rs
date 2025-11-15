use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

pub struct Snowflake(u64);

impl From<u64> for Snowflake {
  fn from(value: u64) -> Self {
    Snowflake(value)
  }
}

impl From<Snowflake> for u64 {
  fn from(snowflake: Snowflake) -> Self {
    snowflake.0
  }
}

impl Snowflake {
  const TIMESTAMP_SHIFT: u64 = 22;
  const NODE_SHIFT: u64 = 17;
  const WORKER_SHIFT: u64 = 12;
  
  const TIMESTAMP_MASK: u64 = 0x1FFFFFFFFFF; // 41 bits
  const NODE_MASK: u64 = 0x1F; // 5 bits
  const WORKER_MASK: u64 = 0x1F; // 5 bits
  const SEQUENCE_MASK: u64 = 0xFFF; // 12 bits

  pub fn new(timestamp: u64, node: u8, worker: u8, sequence: u16) -> Self {
    let id = 0u64
      | ((timestamp & Self::TIMESTAMP_MASK) << Self::TIMESTAMP_SHIFT)
      | ((node as u64 & Self::NODE_MASK) << Self::NODE_SHIFT)
      | ((worker as u64 & Self::WORKER_MASK) << Self::WORKER_SHIFT)
      | (sequence as u64 & Self::SEQUENCE_MASK);
    
    Snowflake(id)
  }

  pub fn get_date(&self) -> u64 {
    (self.0 >> Self::TIMESTAMP_SHIFT) & Self::TIMESTAMP_MASK
  }

  pub fn get_node(&self) -> u8 {
    ((self.0 >> Self::NODE_SHIFT) & Self::NODE_MASK) as u8
  }

  pub fn get_worker(&self) -> u8 {
    ((self.0 >> Self::WORKER_SHIFT) & Self::WORKER_MASK) as u8
  }

  pub fn get_sequence(&self) -> u16 {
    (self.0 & Self::SEQUENCE_MASK) as u16
  }

  pub fn as_u64(&self) -> u64 {
    self.0
  }
}

struct GeneratorState {
  last_timestamp: u64,
  sequence: u16
}

pub struct SnowflakeConfig {
  pub epoch: Option<u64>,
  pub node: Option<u8>,
  pub worker: Option<u8>,
}

impl Default for SnowflakeConfig {
  fn default() -> Self {
    Self {
      epoch: None,
      node: None,
      worker: None,
    }
  }
}

impl SnowflakeConfig {
  pub fn new() -> Self {
    Self::default()
  }

  pub fn with_epoch(mut self, epoch: u64) -> Self {
    self.epoch = Some(epoch);
    self
  }

  pub fn with_node(mut self, node: u8) -> Self {
    self.node = Some(node);
    self
  }

  pub fn with_worker(mut self, worker: u8) -> Self {
    self.worker = Some(worker);
    self
  }
}

pub struct SnowflakeGenerator {
  epoch: u64,
  node: u8,
  worker: u8,
  state: Mutex<GeneratorState>
}

impl SnowflakeGenerator {
  const MAX_SEQUENCE: u16 = 4095; // 12 bits

  pub fn new(config: SnowflakeConfig) -> Self {
    let epoch = config.epoch.unwrap_or_else(|| {
      SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("Time went backwards")
        .as_millis() as u64
    });
    let node = config.node.unwrap_or(0);
    let worker = config.worker.unwrap_or(0);

    Self {
      epoch,
      node: node & 0x1F,
      worker: worker & 0x1F,
      state: Mutex::new(GeneratorState {
        last_timestamp: 0,
        sequence: 0
      })
    }
  }

  pub fn default() -> Self {
    Self::new(SnowflakeConfig::default())
  }

  fn current_timestamp(&self) -> u64 {
    SystemTime::now()
      .duration_since(UNIX_EPOCH)
      .expect("Time went backwards")
      .as_millis() as u64
      - self.epoch
  }

  pub fn generate(&self) -> Result<Snowflake, String> {
    let mut state = self.state.lock().unwrap();
    let mut timestamp = self.current_timestamp();

    if timestamp < state.last_timestamp {
      return Err("Clock moved backwards".to_string());
    }

    if timestamp == state.last_timestamp {
      state.sequence = (state.sequence + 1) & Self::MAX_SEQUENCE;
      if state.sequence == 0 {
        // Sequence overflow, wait for next millisecond
        while timestamp <= state.last_timestamp {
          timestamp = self.current_timestamp();
        }
      }
    } else {
      state.sequence = 0;
    }

    state.last_timestamp = timestamp;

    Ok(Snowflake::new(
      timestamp,
      self.node,
      self.worker,
      state.sequence,
    ))
  }

  pub fn generate_bulk(&self, count: usize) -> Result<Vec<Snowflake>, String> {
    let mut ids = Vec::with_capacity(count);
    for _ in 0..count {
      ids.push(self.generate()?);
    }

    Ok(ids)
  }
}