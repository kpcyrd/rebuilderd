use crate::args::PkgsSync;
use crate::decompress;
use crate::rules;
use crate::schedule::{Pkg, fetch_url_or_path};
use rebuilderd_common::api::v1::{BinaryPackageReport, PackageReport, SourcePackageReport};
use rebuilderd_common::errors::*;
use rebuilderd_common::http;
use std::collections::BTreeMap;
use std::io::Read;
use tar::Archive;

#[derive(Debug, Clone, PartialEq)]
pub struct AlpinePkg {
    pub name: String,
    pub version: String,
    pub architecture: String,
    pub origin: String,
    pub maintainer: Option<String>,
}

impl Pkg for AlpinePkg {
    fn binary_pkg_name(&self) -> &str {
        &self.name
    }

    fn source_pkg_name(&self) -> Option<&str> {
        Some(&self.origin)
    }

    fn maintainers(&self) -> Box<dyn Iterator<Item = &str> + '_> {
        Box::new(self.maintainer.as_deref().into_iter())
    }
}

/// Parse the text of an APKINDEX: blank-line separated records of `X:value` lines
pub fn parse_index(index: &str) -> Result<Vec<AlpinePkg>> {
    let mut pkgs = Vec::new();
    for record in index.split("\n\n") {
        let mut fields = BTreeMap::new();
        for line in record.lines() {
            if let Some((key, value)) = line.split_once(':') {
                fields.insert(key, value);
            }
        }
        if fields.is_empty() {
            continue;
        }
        let get = |key: &str| {
            fields
                .get(key)
                .map(|v| v.to_string())
                .ok_or_else(|| anyhow!("APKINDEX record is missing field {:?}: {:?}", key, record))
        };
        let name = get("P")?;
        pkgs.push(AlpinePkg {
            version: get("V")?,
            architecture: get("A")?,
            // packages built before origin was recorded are their own origin
            origin: get("o").unwrap_or_else(|_| name.clone()),
            maintainer: get("m").ok(),
            name,
        });
    }
    Ok(pkgs)
}

/// Extract the APKINDEX file from APKINDEX.tar.gz (signature stream, then index stream)
pub fn extract_index(bytes: &[u8]) -> Result<String> {
    let comp = decompress::detect_compression(bytes);
    let tar = decompress::stream(comp, bytes)?;
    let mut archive = Archive::new(tar);
    for entry in archive.entries()? {
        let mut entry = entry?;
        if entry.path()?.as_os_str() == "APKINDEX" {
            let mut index = String::new();
            entry.read_to_string(&mut index)?;
            return Ok(index);
        }
    }
    bail!("No APKINDEX file found in index archive")
}

/// One build per (origin, version): all subpackages come out of the same APKBUILD run
pub fn group(repo_url: &str, repo: &str, pkgs: Vec<AlpinePkg>) -> Vec<SourcePackageReport> {
    let mut groups = BTreeMap::<(String, String), SourcePackageReport>::new();
    for pkg in pkgs {
        let url = format!("{}/{}-{}.apk", repo_url, pkg.name, pkg.version);
        let group = groups
            .entry((pkg.origin.clone(), pkg.version.clone()))
            .or_insert_with(|| SourcePackageReport {
                name: pkg.origin.clone(),
                version: pkg.version.clone(),
                url: url.clone(),
                artifacts: Vec::new(),
            });
        // keep the build input url stable, regardless of index order
        if url < group.url {
            group.url = url.clone();
        }
        group.artifacts.push(BinaryPackageReport {
            name: pkg.name,
            version: pkg.version,
            component: Some(repo.to_string()),
            architecture: pkg.architecture,
            url,
        });
        group.artifacts.sort();
    }
    groups.into_values().collect()
}

pub async fn sync(http: &http::Client, sync: &PkgsSync) -> Result<Vec<PackageReport>> {
    let mut reports = Vec::new();
    for release in &sync.releases {
        let source = release.source(&sync.source).trim_end_matches('/');
        for arch in &sync.architectures {
            let mut report = PackageReport {
                distribution: "alpine".to_string(),
                release: Some(release.name().to_string()),
                architecture: arch.clone(),
                packages: Vec::new(),
                prune_unseen: false,
            };

            for repo in &sync.components {
                // the backend parses release and repo back out of this path
                let repo_url = format!("{}/{}/{}/{}", source, release.name(), repo, arch);
                let apkindex_url = format!("{repo_url}/APKINDEX.tar.gz");
                let Some(bytes) = fetch_url_or_path(http, &apkindex_url).await? else {
                    info!("APKINDEX not found at {apkindex_url:?}, skipping");
                    continue;
                };

                info!("Parsing index ({} bytes)...", bytes.len());
                let pkgs = parse_index(&extract_index(&bytes)?)?
                    .into_iter()
                    .filter(|pkg| rules::matches(sync, pkg, repo))
                    .collect();
                report.packages.extend(group(&repo_url, repo, pkgs));
            }

            reports.push(report);
        }
    }
    Ok(reports)
}

#[cfg(test)]
mod tests {
    use super::*;

    const INDEX: &str = "C:Q1NH6x7ZVrTqn3VGktcofFNWa+fmQ=
P:7zip
V:26.01-r0
A:x86_64
o:7zip
t:1781823476
c:95517ce1c51299aab27993a87b4d44f996ca1cba

C:Q1QhwzEGDw6mRDN0M3vS4tlQ3MSFY=
P:7zip-doc
V:26.01-r0
A:x86_64
o:7zip
t:1781823476
c:95517ce1c51299aab27993a87b4d44f996ca1cba

C:Q1RDuKalflGO21hEVkqHv/1mVEbTc=
P:aaudit
V:0.7.2-r3
A:x86_64
o:aaudit
m:Timo Teräs <timo.teras@iki.fi>
t:1760746947
c:1d7c62047a4f129ef4b5bb8adbdc8a2f9072e5da

";

    #[test]
    fn test_parse_index() {
        let pkgs = parse_index(INDEX).unwrap();
        assert_eq!(pkgs.len(), 3);
        assert_eq!(
            pkgs[2],
            AlpinePkg {
                name: "aaudit".to_string(),
                version: "0.7.2-r3".to_string(),
                architecture: "x86_64".to_string(),
                origin: "aaudit".to_string(),
                maintainer: Some("Timo Teräs <timo.teras@iki.fi>".to_string()),
            }
        );
        assert_eq!(pkgs[0].maintainers().count(), 0);
    }

    #[test]
    fn test_group_subpackages_by_origin() {
        let repo_url = "https://dl-cdn.alpinelinux.org/alpine/v3.24/main/x86_64";
        let mut pkgs = parse_index(INDEX).unwrap();
        // index order must not change the build input url
        pkgs.reverse();
        let groups = group(repo_url, "main", pkgs);

        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].name, "7zip");
        assert_eq!(
            groups[0].url,
            "https://dl-cdn.alpinelinux.org/alpine/v3.24/main/x86_64/7zip-26.01-r0.apk"
        );
        let names = groups[0]
            .artifacts
            .iter()
            .map(|a| a.name.as_str())
            .collect::<Vec<_>>();
        assert_eq!(names, ["7zip", "7zip-doc"]);
        assert_eq!(groups[0].artifacts[1].component.as_deref(), Some("main"));
        assert_eq!(groups[1].name, "aaudit");
    }
}
