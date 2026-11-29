//! Base64 (alfabet standardowy, z `=` na końcu, bez łamania linii) – tak jak
//! `android.util.Base64` z `NO_WRAP`; dokładne bajty plików między Rustem a Kotlinem.

const ALFABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn do_base64(bajty: &[u8]) -> String {
    let mut tekst = String::with_capacity(bajty.len().div_ceil(3) * 4);
    for grupa in bajty.chunks(3) {
        let mut liczba = 0u32;
        for (i, &bajt) in grupa.iter().enumerate() {
            liczba |= (bajt as u32) << (16 - 8 * i);
        }
        for i in 0..4 {
            if i <= grupa.len() {
                tekst.push(ALFABET[(liczba >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                tekst.push('=');
            }
        }
    }
    tekst
}

/// Dekoduje Base64 (alfabet standardowy, z `=` na końcu, bez łamania linii) –
/// tak koduje `android.util.Base64` z `NO_WRAP`. `None` przy złym znaku albo długości.
pub fn z_base64(tekst: &str) -> Option<Vec<u8>> {
    let znaki = tekst.trim_end_matches('=').as_bytes();
    if !tekst.len().is_multiple_of(4) || tekst.len() - znaki.len() > 2 {
        return None;
    }
    let wartosc = |znak: u8| -> Option<u32> {
        Some(match znak {
            b'A'..=b'Z' => znak - b'A',
            b'a'..=b'z' => znak - b'a' + 26,
            b'0'..=b'9' => znak - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        } as u32)
    };
    let mut bajty = Vec::with_capacity(znaki.len() * 3 / 4);
    for grupa in znaki.chunks(4) {
        if grupa.len() == 1 {
            return None;
        }
        let mut liczba = 0u32;
        for (i, &znak) in grupa.iter().enumerate() {
            liczba |= wartosc(znak)? << (18 - 6 * i);
        }
        bajty.extend_from_slice(&liczba.to_be_bytes()[1..grupa.len()]);
    }
    Some(bajty)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn znane_przyklady() {
        assert_eq!(do_base64(b""), "");
        assert_eq!(do_base64(b"f"), "Zg==");
        assert_eq!(do_base64(b"fo"), "Zm8=");
        assert_eq!(do_base64(b"foo"), "Zm9v");
        assert_eq!(do_base64(&[0xb3, 0xff, 0x00, 0x3e]), "s/8APg==");
        assert_eq!(z_base64("s/8APg==").unwrap(), [0xb3, 0xff, 0x00, 0x3e]);
    }

    #[test]
    fn tam_i_z_powrotem_wszystkie_bajty() {
        let bajty: Vec<u8> = (0..=255).chain((0..=255).rev()).collect();
        for dlugosc in 0..bajty.len() {
            let kawalek = &bajty[..dlugosc];
            assert_eq!(z_base64(&do_base64(kawalek)).unwrap(), kawalek);
        }
    }

    #[test]
    fn zly_tekst_odrzucony() {
        assert_eq!(z_base64("Zg="), None);
        assert_eq!(z_base64("Z==="), None);
        assert_eq!(z_base64("Zm9v!A=="), None);
    }
}
