pub trait Encode {
    fn encode(value: &str) -> String;
}

pub trait Decode {
    fn decode(value: &str) -> String;
}
