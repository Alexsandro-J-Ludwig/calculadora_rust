use std::io::{self, Write};

// Calculadora em Rust pois é uma forma que sei para desenvolver e aprender uma nova linguagem totalmnete nova

fn main() {
    // Definicao das variaveis, nao e necessario especificar o tipo, mas eh uma boa pratica pra evitar erros do compilador Rust
    // Alem disso, input foi feito como uma funcao auxiliar para evitar duplicacao de codigo
    let n1_str = input("Digite o primeiro número: ");
    let n2_str = input("Digite o segundo número: ");
    let operador = input("Digite o operador (+, -, *, /): ");

    aux(n1_str, n2_str, operador)
}

// Metodo auxiliar das funcoes de calculo com diversar mudancas de paradigma de linguagens de alto nivel
fn aux(n1:String, n2:String, operador:String) {
    // Todo objeto declaravel pelo terminal sempre sera uma string e deve ser passada para o formato numerico disponivel
    //=================== Tipos de dados numéricos inteiros ====================
    // i8   -> Inteiro com sinal,  8 bits:  -128 até 127
    // u8   -> Inteiro sem sinal,  8 bits:   0 até 255

    // i16  -> Inteiro com sinal, 16 bits: -32.768 até 32.767
    // u16  -> Inteiro sem sinal, 16 bits:   0 até 65.535

    // i32  -> Inteiro com sinal, 32 bits: -2.147.483.648 até 2.147.483.647
    // u32  -> Inteiro sem sinal, 32 bits:   0 até 4.294.967.295

    // i64  -> Inteiro com sinal, 64 bits: -2^63 até 2^63 - 1
    // u64  -> Inteiro sem sinal, 64 bits:   0 até 2^64 - 1

    // i128 -> Inteiro com sinal, 128 bits: -2^127 até 2^127 - 1
    // u128 -> Inteiro sem sinal, 128 bits:   0 até 2^128 - 1

    // isize -> Inteiro com sinal, tamanho depende da arquitetura (32 ou 64 bits)
    // usize -> Inteiro sem sinal, mesmo caso acima
    // Ideal para indexar arrays, ponteiros etc.
    //===========================================================================

    // Exemplo:
    // let idade: u8 = 25;

    //=================== Literais numéricos em Rust ===================

    // Decimal: Base 10 (padrão)
    // Ex: 123_456 (underscores são só para facilitar leitura, o valor é 123456)

    // Hexadecimal: Base 16 (prefixo 0x)
    // Ex: 0xff (255 em decimal) — muito usado em cores e manipulação de bits

    // Octal: Base 8 (prefixo 0o)
    // Ex: 0o77 (63 em decimal)

    // Binário: Base 2 (prefixo 0b)
    // Ex: 0b1010 (10 em decimal) — útil em lógica binária e sistemas embarcados

    // Notação científica (para floats):
    // Ex: 1.5e2 = 150.0 (1.5 × 10²)

    // Separadores (_):
    // Rust permite separar grandes números com `_` para legibilidade
    // Ex: 1_000_000 == 1000000

    // Tipo padrão:
    // - Inteiros: i32
    // - Flutuantes: f64
    // Você pode especificar tipo com sufixo:
    // Ex: let x = 42u8; let y = 3.14f32;
    //==================================================================
    let n1:i32 = n1.parse::<i32>().expect("n1 to parse");
    let n2:i32 = n2.parse::<i32>().expect("n2 to parse");
    let resultado = match operador.trim() {
        "+" => n1 + n2,
        "-" => n1 - n2,
        "*" => n1 * n2,
        "/" => {
            if n2 == 0 {
                eprintln!("Erro: Divisão por zero.");
                return;
            }
            n1 / n2
        },
        op => { eprintln!("Unrecognized operador \"{}\"", operador); std::process::exit(1); }
    };

    println!("Resultado: {}", resultado);
}

fn input(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().unwrap();

    let mut buffer = String::new();
    io::stdin().read_line(&mut buffer).expect("Failed");
    buffer.trim().to_string()
}