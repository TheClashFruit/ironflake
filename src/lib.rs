pub mod snowflake;

pub use snowflake::{Snowflake, SnowflakeConfig, SnowflakeGenerator};

// Tests:
#[cfg(test)]
mod tests {
  use super::snowflake::*;

  #[test]
  fn test_generate_single_id() {
    let generator = SnowflakeGenerator::new(SnowflakeConfig {
      epoch: Some(0),
      node: Some(0),
      worker: Some(0)
    });

    let id = generator.generate().unwrap();
    assert!(id.as_u64() > 0);

    println!("Single: {:?} ({}; {})", id.as_u64(), id.get_date(), id.get_sequence());
  }

  #[test]
  fn test_generate_multiple_ids() {
    let generator = SnowflakeGenerator::new(SnowflakeConfig {
      epoch: Some(0),
      node: Some(0),
      worker: Some(0)
    });

    let ids = generator.generate_bulk(10).unwrap();

    ids.iter().for_each(|id| {
      assert!(id.as_u64() > 0);
    });

    let id = ids.last().unwrap();

    println!("Multiple Last: {:?} ({}; {})", id.as_u64(), id.get_date(), id.get_sequence());
  }
}
