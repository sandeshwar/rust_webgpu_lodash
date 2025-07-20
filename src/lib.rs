pub mod array;
pub mod gpu_context;
pub mod collection;
pub mod cpu;
pub mod dispatcher;
pub mod gpu;

use dispatcher::Dispatcher;
use once_cell::sync::Lazy;

static DISPATCHER: Lazy<Dispatcher> = Lazy::new(Dispatcher::new);

pub fn head<'a, T>(array: &'a [T]) -> Option<&'a T> {
    DISPATCHER.head(array)
}

pub fn map(array: &[f32]) -> Vec<f32> {
    DISPATCHER.map(array)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_head() {
        let array = vec![1, 2, 3];
        assert_eq!(head(&array), Some(&1));

        let empty_array: Vec<i32> = vec![];
        assert_eq!(head(&empty_array), None);
    }
}
