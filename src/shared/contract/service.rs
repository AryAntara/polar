/// A sendable future that resolves to the specified output.
pub trait AsyncResult<T>: Future<Output = T> + Send {}
impl<T, F: Future<Output = T> + Send> AsyncResult<T> for F {}
