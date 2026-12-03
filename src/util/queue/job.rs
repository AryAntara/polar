pub type JobError = Box<dyn std::error::Error>;
pub type JobResult = Result<(), JobError>;
