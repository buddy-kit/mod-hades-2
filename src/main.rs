mod save;
fn main() -> anyhow::Result<()> {
    let path = std::env::args_os().nth(1).expect("profile");
    let v = save::read(path.as_ref())?;
    println!(
        "Revision {} · {} archived nights",
        v["Revision"],
        v["GameState"]["RunHistory"]
            .as_object()
            .map_or(0, |h| h.len())
    );
    Ok(())
}
