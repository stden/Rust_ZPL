// Тест rxing API для определения правильного использования
use rxing::BarcodeFormat;
use rxing::Writer;
use rxing::oned::Code128Writer;

fn main() {
    println!("🔬 Тестирование rxing API для Code128\n");

    let writer = Code128Writer::default(); // Используем Default трейт
    let data = "TEST123";

    println!("Попытка 1: encode() с параметрами (data, format, width, height)");
    match writer.encode(data, &BarcodeFormat::CODE_128, 200, 50) {
        Ok(matrix) => {
            println!("  ✅ Успех!");
            println!(
                "  Размер матрицы: {} × {}",
                matrix.getWidth(),
                matrix.getHeight()
            );

            // Выводим первые несколько строк
            println!("  Первая строка (первые 20 бит):");
            print!("  ");
            for x in 0..20.min(matrix.getWidth()) {
                if matrix.get(x, 0) {
                    print!("█");
                } else {
                    print!(" ");
                }
            }
            println!();
        }
        Err(e) => {
            println!("  ❌ Ошибка: {:?}", e);
        }
    }

    println!("\nПопытка 2: encode_with_hints()");
    match writer.encode_with_hints(data, &BarcodeFormat::CODE_128, 200, 50, &Default::default()) {
        Ok(matrix) => {
            println!("  ✅ Успех!");
            println!("  Размер: {} × {}", matrix.getWidth(), matrix.getHeight());
        }
        Err(e) => {
            println!("  ❌ Ошибка: {:?}", e);
        }
    }

    println!("\n✅ Тест завершён!");
}
