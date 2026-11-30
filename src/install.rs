use std::{fmt, future::Future, pin::Pin};

use laravel::console::Console;

type Step = Box<
    dyn for<'a> FnOnce(
            &'a mut Console,
        ) -> Pin<Box<dyn Future<Output = laravel::Result<()>> + Send + 'a>>
        + Send,
>;

/// An explicit, ordered installation plan run by a package's console command.
///
/// Steps can prompt through the native console and use application services. The
/// first error stops the plan; successful earlier steps are not rolled back.
#[must_use]
pub struct InstallCommand {
    package: &'static str,
    steps: Vec<(&'static str, Step)>,
}

impl InstallCommand {
    /// Start an installation plan for a package.
    pub fn new(package: &'static str) -> Self {
        Self {
            package,
            steps: Vec::new(),
        }
    }

    /// Add a named asynchronous step. Use `Box::pin(async move { ... })` in the callback.
    pub fn step<F>(mut self, name: &'static str, step: F) -> Self
    where
        F: for<'a> FnOnce(
                &'a mut Console,
            )
                -> Pin<Box<dyn Future<Output = laravel::Result<()>> + Send + 'a>>
            + Send
            + 'static,
    {
        self.steps.push((name, Box::new(step)));
        self
    }

    /// Execute the steps in order and print completion only after all succeed.
    ///
    /// # Errors
    /// Returns the first step's error unchanged. No later steps execute.
    pub async fn run(self, console: &mut Console) -> laravel::Result<()> {
        for (name, step) in self.steps {
            console.line(name);
            step(console).await?;
        }
        console.line(format!("{} has been installed!", self.package));
        Ok(())
    }
}

impl fmt::Debug for InstallCommand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("InstallCommand")
            .field("package", &self.package)
            .field(
                "steps",
                &self.steps.iter().map(|(name, _)| name).collect::<Vec<_>>(),
            )
            .finish()
    }
}
