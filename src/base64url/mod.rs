use crate::encoding::{Decode, Encode};

const CHAR_TABLE: &[u8; 64] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

fn bitwise_encoding(input: &[u8]) -> Vec<u8> {
    let mut result: Vec<u8> = Vec::with_capacity(4 * input.len() / 3 + 1);

    for chunk in input.chunks(3) {
        let mut left_shifted_by_eight: u32 = 0;
        let mut reverse_index = chunk.len();

        for index in 0..chunk.len() {
            reverse_index -= 1;
            left_shifted_by_eight |= (chunk[index] as u32) << (8 * reverse_index);
        }

        match chunk.len() {
            2 => left_shifted_by_eight = left_shifted_by_eight << 2,
            1 => left_shifted_by_eight = left_shifted_by_eight << 4,
            _ => {}
        }

        for index in (0..chunk.len() + 1).rev() {
            let right_shifted = ((left_shifted_by_eight >> (6 * index)) & 0x3f) as u8;
            result.push(right_shifted);
        }
    }

    result
}

pub struct Base64Url;

impl Encode for Base64Url {
    fn encode(value: &str) -> String {
        let mut digest = String::with_capacity(4 * value.len() / 3 + 1);

        let encoded_bytes = bitwise_encoding(value.as_bytes());

        encoded_bytes
            .into_iter()
            .for_each(|i| digest.push(CHAR_TABLE[i as usize] as char));

        digest
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_base64url_bitwise_conversion_with_1_value() {
        assert_eq!(bitwise_encoding([255].as_slice()), vec![63, 48]);
        assert_eq!(bitwise_encoding([89].as_slice()), vec![22, 16]);
    }

    #[test]
    fn test_base64url_bitwise_conversion_with_2_values() {
        assert_eq!(bitwise_encoding([89, 116].as_slice()), vec![22, 23, 16]);
    }

    #[test]
    fn test_base64url_bitwise_conversion_with_3_values() {
        assert_eq!(
            bitwise_encoding([108, 92, 4].as_slice()),
            vec![27, 5, 48, 4]
        );
    }

    #[test]
    fn test_base64url_bitwise_conversion_with_4_values() {
        assert_eq!(
            bitwise_encoding([47, 94, 50, 59].as_slice()),
            vec![11, 53, 56, 50, 14, 48]
        );
    }

    #[test]
    fn test_encode() {
        assert_eq!(Base64Url::encode("<<?"), "PDw_");
        assert_eq!(Base64Url::encode("??>"), "Pz8-");
        assert_eq!(Base64Url::encode(">"), "Pg");
        assert_eq!(Base64Url::encode("<<???>>"), "PDw_Pz8-Pg");
    }

    #[test]
    fn test_encode_1_char() {
        assert_eq!(Base64Url::encode("h"), "aA")
    }

    #[test]
    fn test_encode_2_chars() {
        assert_eq!(Base64Url::encode("tO"), "dE8")
    }

    #[test]
    fn test_encode_3_chars() {
        assert_eq!(Base64Url::encode("Bob"), "Qm9i")
    }

    #[test]
    fn test_encode_4_chars() {
        assert_eq!(Base64Url::encode("Azzy"), "QXp6eQ")
    }

    #[test]
    fn test_encode_divisible_by_3() {
        assert_eq!(Base64Url::encode("divisibleby3"), "ZGl2aXNpYmxlYnkz");
    }

    #[test]
    fn test_encode_indivisible_by_3() {
        assert_eq!(Base64Url::encode("indivisibleby3"), "aW5kaXZpc2libGVieTM");
    }
}
