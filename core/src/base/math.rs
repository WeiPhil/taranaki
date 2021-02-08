/// Rounds up an unsigend 32 bit integer to the closest upper power of 2
pub fn upper_pow_2_u32(value: u32) -> u32 {
    let mut ret = value;
    ret -= 1;
    ret |= ret >> 1;
    ret |= ret >> 2;
    ret |= ret >> 4;
    ret |= ret >> 8;
    ret |= ret >> 16;
    ret + 1
}
