use std::collections::HashMap;

const CODE_LEN: usize = 8;

/// Рекурсивная генерация матрицы Уолша
fn walsh_matrix(n: usize) -> Vec<Vec<i32>> {
    if n == 1 {
        return vec![vec![1]];
    }

    let prev = walsh_matrix(n / 2);
    let mut result = Vec::new();

    for row in &prev {
        let mut r = row.clone();
        r.extend(row);
        result.push(r);
    }

    for row in &prev {
        let mut r = row.clone();
        r.extend(row.iter().map(|x| -x));
        result.push(r);
    }

    result
}

/// ASCII в биты
fn string_to_bits(s: &str) -> Vec<i32> {
    s.bytes()
        .flat_map(|b| (0..8).rev().map(move |i| if (b >> i) & 1 == 1 { 1 } else { -1 }))
        .collect()
}

/// Биты в ASCII
fn bits_to_string(bits: &[i32]) -> String {
    bits.chunks(8)
        .map(|chunk| {
            let mut byte = 0u8;
            for (i, &b) in chunk.iter().enumerate() {
                if b == 1 {
                    byte |= 1 << (7 - i);
                }
            }
            byte as char
        })
        .collect()
}

/// Кодирование CDMA
fn encode(bits: &[i32], code: &[i32]) -> Vec<i32> {
    let mut signal = Vec::new();
    for &bit in bits {
        for &c in code {
            signal.push(bit * c);
        }
    }
    signal
}

/// Декодирование CDMA
fn decode(signal: &[i32], code: &[i32]) -> Vec<i32> {
    signal
        .chunks(CODE_LEN)
        .map(|chunk| {
            let sum: i32 = chunk.iter().zip(code).map(|(s, c)| s * c).sum();
            if sum > 0 { 1 } else { -1 }
        })
        .collect()
}

fn main() {
    let stations: HashMap<&str, &str> = HashMap::from([
        ("A", "GOD"),
        ("B", "CAT"),
        ("C", "HAM"),
        ("D", "SUN"),
    ]);

    let walsh = walsh_matrix(CODE_LEN);

    let mut encoded_signals = Vec::new();
    let mut codes = HashMap::new();

    println!("Передатчики:\n");

    for (i, (name, word)) in stations.iter().enumerate() {
        let code = &walsh[i];
        let bits = string_to_bits(word);
        let signal = encode(&bits, code);

        println!("Станция {}: {}", name, word);
        println!("Код Уолша: {:?}\n", code);

        encoded_signals.push(signal);
        codes.insert(*name, code.clone());
    }

    // Суммарный сигнал 
    let signal_len = encoded_signals[0].len();
    let mut channel = vec![0; signal_len];

    for sig in encoded_signals {
        for (i, v) in sig.iter().enumerate() {
            channel[i] += v;
        }
    }

    println!("Приёмники:\n");

    for (name, code) in codes {
        let bits = decode(&channel, &code);
        let word = bits_to_string(&bits);
        println!("Приёмник {} принял слово: {}", name, word);
    }
}