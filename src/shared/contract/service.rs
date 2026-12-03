use crate::state::AppState;

/// A sendable future that resolves to the specified output.
pub trait AsyncResult<T>: Future<Output = T> + Send {}
impl<T, F: Future<Output = T> + Send> AsyncResult<T> for F {}

pub trait ServiceContract {
    /// Dependencies required to create the service.
    type Deps;

    /// Create a service from application state and its dependencies.
    fn boot(state: AppState, deps: Self::Deps) -> Self;
}
