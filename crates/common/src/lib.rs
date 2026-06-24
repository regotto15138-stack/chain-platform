pub mod utils;

pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use crate::utils::codec::{decode, encode};
    use crate::utils::key_pair::{generate_key_pair, sign, verify};
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }

    #[test]
    fn test_codec() {
        let vec = encode(&"hello world".to_owned());
        println!("{:?}", vec);
        let str: String = decode(&vec);
        println!("{:?}", str);
    }

    #[test]
    fn test_key_pair() {
        let pair = generate_key_pair();
        println!("{:?}", pair);
        let signature = sign(pair.private_key, "hhh".as_bytes());
        println!("{:?}", signature);
        let res = verify(pair.public_key, "hhh".as_bytes(), &signature);
        println!("{:?}", res);
    }

}
