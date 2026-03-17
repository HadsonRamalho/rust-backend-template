pub fn validate_cpf(cpf: &str) -> bool {
    let cpf: Vec<u8> = cpf.chars().filter(|c| c.is_digit(10)).map(|c| c.to_digit(10).unwrap() as u8).collect();
    if cpf.len() != 11 || cpf.iter().all(|&d| d == cpf[0]) { return false; }
    let soma1: u32 = cpf.iter().take(9).enumerate().map(|(i, &d)| (10 - i as u32) * d as u32).sum();
    let dig1 = if soma1 % 11 < 2 { 0 } else { 11 - (soma1 % 11) };
    let soma2: u32 = cpf.iter().take(10).enumerate().map(|(i, &d)| (11 - i as u32) * d as u32).sum();
    let dig2 = if soma2 % 11 < 2 { 0 } else { 11 - (soma2 % 11) };
    cpf[9] == dig1 as u8 && cpf[10] == dig2 as u8
}

pub fn validate_cnpj(cnpj: &str) -> bool {
    let cnpj: Vec<u8> = cnpj.chars().filter(|c| c.is_digit(10)).map(|c| c.to_digit(10).unwrap() as u8).collect();
    if cnpj.len() != 14 || cnpj.windows(2).all(|w| w[0] == w[1]) { return false; }
    let calc_digito = |slice: &[u8], pesos: &[u8]| -> u8 {
        let soma: u32 = slice.iter().zip(pesos.iter()).map(|(&d, &p)| (d as u32) * (p as u32)).sum();
        let resto = soma % 11;
        if resto < 2 { 0 } else { (11 - resto) as u8 }
    };
    let d1 = calc_digito(&cnpj[0..12], &[5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2]);
    let d2 = calc_digito(&[&cnpj[0..12], &[d1]].concat(), &[6, 5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2]);
    cnpj[12] == d1 && cnpj[13] == d2
}

pub fn format_document(doc: &str) -> Result<String, String> {
    let nums: String = doc.chars().filter(|c| c.is_digit(10)).collect();
    match nums.len() {
        11 => Ok(format!("{}.{}.{}-{}", &nums[0..3], &nums[3..6], &nums[6..9], &nums[9..11])),
        14 => Ok(format!("{}.{}.{}/{}-{}", &nums[0..2], &nums[2..5], &nums[5..8], &nums[8..12], &nums[12..14])),
        _ => Err("Invalid document length".to_string()),
    }
}
