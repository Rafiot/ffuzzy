use pyo3::prelude::*;

#[pymodule]
mod pyffuzy {

    use pyo3::{exceptions::{PyIOError, PyValueError}, prelude::*};

    #[pyclass]
    #[derive(Default)]
    struct SSDeep {
        g: ssdeep::Generator
    }

    #[pymethods]
    impl SSDeep {
        #[new]
        fn new() -> Self {
            Self { g: ssdeep::Generator::new() }
        }

        fn update(&mut self, buffer: &[u8]){
            self.g.update(buffer);
        }

        fn digest(&self) -> Result<String, SSDeepGeneratorError> {
            let hash = self.g.finalize()?;
            Ok(hash.to_string())
        }
    }

    struct SSDeepGeneratorOrIOError(ssdeep::GeneratorOrIOError);

    impl From<ssdeep::GeneratorOrIOError> for SSDeepGeneratorOrIOError {
        fn from(other: ssdeep::GeneratorOrIOError) -> Self {
            match other {
                ssdeep::GeneratorOrIOError::GeneratorError(err) => Self(ssdeep::GeneratorOrIOError::GeneratorError(err)),
                ssdeep::GeneratorOrIOError::IOError(err) => Self(ssdeep::GeneratorOrIOError::IOError(err))
            }
        }
    }

    impl From<SSDeepGeneratorOrIOError> for PyErr {
        fn from(error: SSDeepGeneratorOrIOError) -> Self {
            match error.0 {
                ssdeep::GeneratorOrIOError::GeneratorError(err) => PyValueError::new_err(err.to_string()),
                ssdeep::GeneratorOrIOError::IOError(err) => PyIOError::new_err(err.to_string()),
            }
        }
    }

    struct SSDeepGeneratorError(ssdeep::GeneratorError);

    impl From<ssdeep::GeneratorError> for SSDeepGeneratorError {
        fn from(other: ssdeep::GeneratorError) -> Self {
            Self(other)
        }
    }

    impl From<SSDeepGeneratorError> for PyErr {
        fn from(error: SSDeepGeneratorError) -> Self {
            PyValueError::new_err(error.0.to_string())
        }
    }
    
    #[pyfunction]
    fn hash_file(path: String) -> Result<String, SSDeepGeneratorOrIOError>{
        let h = ssdeep::hash_file(path)?;
        Ok(h.to_string())
    }

    #[pyfunction]
    fn compare(left: &str, right: &str) -> PyResult<u32> {
        ssdeep::compare(left, right).map_err(|e| PyValueError::new_err(e.to_string()))
    }

    #[pyfunction]
    fn hash_buffer(buffer: &[u8]) -> Result<String, SSDeepGeneratorError>{
        let mut generator = ssdeep::Generator::new();
        generator.set_fixed_input_size_in_usize(buffer.len())?;
        generator.update(buffer);
        let hash = generator.finalize()?;
        Ok(hash.to_string())
    }

}