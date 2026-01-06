fn accum(s:&str)->String 
{
    let ans: String = s
                      .chars()
                      .enumerate()
                      .map(|(ind, c)| 
                      {
                            // to_uppercase() returns an iterator; collect it to a String
                            let upper = c.to_uppercase().to_string();
                            let lower = c.to_lowercase().to_string();
                            format!("{}{}{}", upper, lower.repeat(ind), if ind == s.len()-1 {""}else{"-"})
                      })
                     .collect();
    ans
}
