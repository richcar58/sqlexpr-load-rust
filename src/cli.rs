use clap::Parser;

#[derive(Parser, Debug)]
#[command(name = "sqlexpr-load-rust")]
#[command(about = "Load testing harness for sqlexpr-rust library")]
pub struct Args {
    #[arg(long, default_value_t = 1)]
    #[arg(help = "Number of times to evaluate each expression (must be >= 1)")]
    pub iterations: usize,
}

impl Args {
    pub fn validate(&self) -> Result<(), String> {
        if self.iterations < 1 {
            return Err(format!(
                "Invalid iterations value: {}. Must be >= 1",
                self.iterations
            ));
        }
        Ok(())
    }
}
