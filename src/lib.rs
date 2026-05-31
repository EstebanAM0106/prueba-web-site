use wasm_bindgen::prelude::*;

// Esta macro le dice a Rust que esta función debe ser accesible desde JavaScript/HTML
#[wasm_bindgen]
pub fn calcular(num1: f32, num2: f32, op: &str) -> String {
    let resultado = match op {
        "add" => num1 + num2,
        "sub" => num1 - num2,
        "mul" => num1 * num2,
        "div" => {
            if num2 == 0.0 {
                return "Error: División por cero".to_string();
            }
            num1 / num2
        },
        _ => return "Error: Operación no válida".to_string(),
    };
    
    // Devolvemos el resultado formateado como String
    format!("{:.2}", resultado)
}