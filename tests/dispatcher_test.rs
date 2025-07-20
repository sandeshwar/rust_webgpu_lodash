use lodestone::map;

#[test]
fn test_map_cpu_fallback() {
    let data = vec![1.0; 1023]; // Below threshold
    let result = map(&data);
    let expected: Vec<f32> = data.iter().map(|&x| x * 2.0).collect();
    assert_eq!(result, expected);
}

#[test]
fn test_map_gpu_dispatch() {
    let data = vec![1.0; 1025]; // Above threshold
    let result = map(&data);
    let expected: Vec<f32> = data.iter().map(|&x| x * 2.0).collect();
    assert_eq!(result, expected);
}

#[test]
fn test_map_empty_array() {
    let data: Vec<f32> = vec![];
    let result = map(&data);
    assert_eq!(result, Vec::<f32>::new());
}

#[test]
fn test_map_single_element() {
    let data = vec![5.0];
    let result = map(&data);
    assert_eq!(result, vec![10.0]);
}

#[test]
fn test_map_exact_threshold() {
    let data = vec![1.0; 1024]; // Exactly at threshold
    let result = map(&data);
    let expected: Vec<f32> = data.iter().map(|&x| x * 2.0).collect();
    assert_eq!(result, expected);
}

#[test]
fn test_map_large_dataset() {
    let data = vec![2.5; 5000]; // Well above threshold
    let result = map(&data);
    let expected: Vec<f32> = data.iter().map(|&x| x * 2.0).collect();
    assert_eq!(result, expected);
}
