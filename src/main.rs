mod model;
mod save;
fn main() -> anyhow::Result<()> {
    let path = std::env::args_os().nth(1).expect("profile");
    let p = model::profile(&save::read(path.as_ref())?);
    println!("{}", serde_json::to_string_pretty(&p)?);
    Ok(())
}
