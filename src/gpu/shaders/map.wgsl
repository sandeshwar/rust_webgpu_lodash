@group(0) @binding(0)
var<storage, read> input: array<f32>;

@group(0) @binding(1)
var<storage, read_write> output: array<f32>;

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) global_id: vec3<u32>) {
    let index = global_id.x;
    
    // Bounds check to prevent out-of-bounds access
    if (index >= arrayLength(&input)) {
        return;
    }
    
    // A simple map operation: multiply by 2
    output[index] = input[index] * 2.0;
}
