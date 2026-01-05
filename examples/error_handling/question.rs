#![allow(unused)]

fn f1() -> Result<u32, String> {
    println!("f1");
    Ok(1)
}

fn f2() -> Result<u32, String> {
    println!("f2");
    Ok(2)
}

fn f1_f2_match() -> Result<u32, String> {
    let res_1 = f1();
    let out_1 = match res_1 {
        Ok(val) => val,
        Err(err) => {
            return Err("error from f1".to_string());
        }
    };
    let res_2 = f2();
    let out_2 = match res_2 {
        Ok(val) => val,
        Err(err) => {
            return Err("error from f2".to_string());
        }
    };
    Ok(out_1 + out_2)
}

fn f1_f2_question_mark() -> Result<u32, String> {
    let out_1 = f1()?;
    let out_2 = f2()?;
    Ok(out_1 + out_2)
}

fn main() {
    let res = f1_f2_question_mark();
    println!("res: {res:?}");
}

fn parse(s: &str) -> Result<u32, String> {
    match s.parse() {
        Ok(val) => Ok(val),
        Err(_) => Err("Failed to parse string into u32".to_string()),
    }
}

pub fn sum(nums: &[&str]) -> Result<u32, String> {
    let mut sum = 0;
    for i in nums {
        sum += parse(i)?;
    }
    Ok(sum)
}

#[test]
fn test_sum() {
    let nums = vec!["1", "2", "3"];
    assert_eq!(sum(&nums), Ok(6));

    let nums = vec!["1", "2", "3", "a"];
    assert_eq!(
        sum(&nums),
        Err("Failed to parse string into u32".to_string())
    );
}

