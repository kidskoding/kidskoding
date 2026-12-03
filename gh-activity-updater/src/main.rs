extern crate dotenvy;

use gh_activity_updater::repo::Repo;
use octocrab::Octocrab;
use octocrab::Page;
use std::fs;

fn find_section_end(content: &str) -> Option<usize> {
    let mut offset = 0;
    for line in content.lines() {
        if line.starts_with("##") && line.to_lowercase().contains("currently working on") {
            return Some(offset + line.len());
        }
        offset += line.len() + 1;
    }
    None
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    let token = std::env::var("GITHUB_TOKEN")?;
    let octocrab = Octocrab::builder()
        .personal_token(token)
        .build()?;

    let repos: Page<Repo> = octocrab
        .get(
            "/users/kidskoding/repos",
            Some(&[("sort", "pushed"), ("per_page", "10")]),
        )
        .await?;

    let mut activity_md = String::new();

    if let Some(repo) = repos.items.iter().find(|r| r.name != "kidskoding") {
        let full_name = format!("kidskoding/{}", repo.name);
        let card_svg = format!(
            "https://github-readme-stats-fast.vercel.app/api/pin/?username=kidskoding&repo={}",
            repo.name
        );
        let repo_url = format!("https://github.com/{full_name}");

        activity_md.push_str(&format!(
            "[![{full_name}]({card_svg})]({repo_url})\n\n"
        ));
    }

    let readme_path = "../README.md";
    let content = fs::read_to_string(readme_path)?;

    let after_header = find_section_end(&content)
        .expect("could not find a '## ... currently working on ...' section in README.md!");

    let rest = &content[after_header..];
    let next_section = rest.find("\n## ").map(|i| after_header + i).unwrap_or(content.len());

    let mut updated_content = String::new();
    updated_content.push_str(&content[..after_header]);
    updated_content.push_str("\n\n");
    updated_content.push_str(&activity_md);
    updated_content.push_str(&content[next_section..]);

    fs::write(readme_path, updated_content)?;

    Ok(())
}
#[cfg(test)]
mod tests {
    use super::find_section_end;

    #[test]
    fn finds_reworded_heading() {
        let md = "# t\n\n## check out what i am currently working on &#9660;\nbody\n\n## next\n";
        let end = find_section_end(md).unwrap();
        assert_eq!(&md[end..], "\nbody\n\n## next\n");
        assert_eq!(find_section_end("# t\n\n## nothing here\n"), None);
    }
}
