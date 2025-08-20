use std::io;
use serde::Deserialize;



#[derive(Deserialize,Debug)]
struct CatFact{
fact:String,
length: i32
}

#[tokio::main]
async fn main()->Result<(),Box<dyn std::error::Error>> {
    let url = "https://catfact.ninja/fact";
   
    loop{
    println!("\nFetching random cat fact...");
    

    let response = reqwest::get(url).await?.text().await?;

    let cat_fact: CatFact = serde_json::from_str(&response)?;
    
    println!("\nFact: {}", cat_fact.fact);
    println!("(This fact is {} characters long.)", cat_fact.length);


    println!("want more? (y/n)");
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("failed to read input");
    if input.chars().next()!=Some('y') {
	println!("Goodbye!");
break;
}
}

   Ok(())
}
