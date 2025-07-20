use rayon::prelude::*;

/// CPU backend for parallel processing using Rayon
pub struct CpuBackend;

impl CpuBackend {
    /// Returns the first element of the array, if any
    pub fn head<'a, T>(&self, array: &'a [T]) -> Option<&'a T> {
        array.first()
    }

    /// Creates a new CPU backend instance
    pub fn new() -> Self {
        Self
    }

    /// Maps a function over an array using parallel processing
    /// 
    /// For small arrays (< 1000 elements), uses sequential processing to avoid
    /// the overhead of parallelization. For larger arrays, uses Rayon's parallel
    /// iterators for better performance.
    pub fn map<T, U, F>(&self, array: &[T], f: F) -> Vec<U>
    where
        T: Copy + Sync,
        U: Send,
        F: Fn(T) -> U + Sync + Send,
    {
        const PARALLEL_THRESHOLD: usize = 1000;
        
        if array.len() < PARALLEL_THRESHOLD {
            // Use sequential processing for small arrays to avoid overhead
            array.iter().map(|&x| f(x)).collect()
        } else {
            // Use parallel processing for larger arrays
            array.par_iter().map(|&x| f(x)).collect()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_map_small_array() {
        let backend = CpuBackend::new();
        let data = vec![1, 2, 3, 4];
        let result = backend.map(&data, |x| x * 2);
        assert_eq!(result, vec![2, 4, 6, 8]);
    }

    #[test]
    fn test_map_large_array() {
        let backend = CpuBackend::new();
        let data: Vec<i32> = (1..=2000).collect(); // Above parallel threshold
        let result = backend.map(&data, |x| x * 2);
        let expected: Vec<i32> = (2..=4000).step_by(2).collect();
        assert_eq!(result, expected);
    }

    #[test]
    fn test_map_with_floats() {
        let backend = CpuBackend::new();
        let data = vec![1.0, 2.5, 3.7, 4.2];
        let result = backend.map(&data, |x| x * 2.0);
        assert_eq!(result, vec![2.0, 5.0, 7.4, 8.4]);
    }

    #[test]
    fn test_map_empty_array() {
        let backend = CpuBackend::new();
        let data: Vec<i32> = vec![];
        let result = backend.map(&data, |x| x * 2);
        assert_eq!(result, Vec::<i32>::new());
    }

    #[test]
    fn test_map_type_conversion() {
        let backend = CpuBackend::new();
        let data = vec![1, 2, 3, 4];
        let result = backend.map(&data, |x| x.to_string());
        assert_eq!(result, vec!["1".to_string(), "2".to_string(), "3".to_string(), "4".to_string()]);
    }
}
