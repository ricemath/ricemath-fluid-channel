//! Executable README examples and documentation acceptance checks.

#[test]
fn readme_quick_start_block_1() -> Result<(), ricemath_fluid_channel::Error> {
    use ricemath_fluid_channel::{Error, Section, manning_discharge, normal_depth};

    // SI inputs: width and depth in m; slope is rise/run; k = 1.
    let section = Section::Rectangular { width: 3.0_f64 };
    let depth = 1.0;
    let discharge = manning_discharge(section, depth, 0.03, 0.001, 1.0)?;
    let recovered = normal_depth(section, discharge, 0.03, 0.001, 1.0)?;
    assert!(discharge > 0.0); // Discharge is in m^3/s.
    assert!((recovered - depth).abs() < 1e-12);
    Ok::<(), Error>(())
}

#[test]
fn readme_sections_and_root_function_index() {
    // Given the root exports, when reading the README, then every function has an index row.
    let readme = include_str!("../README.md");
    let root = include_str!("../src/lib.rs");
    for export in root.split("pub use ").skip(1) {
        let declaration = export.split(';').next().unwrap_or_default();
        let names = declaration.split("::").last().unwrap_or_default();
        for name in names.split(|c: char| !c.is_ascii_alphanumeric() && c != '_') {
            if name.chars().next().is_some_and(|c| c.is_ascii_lowercase()) {
                assert!(readme.contains(&format!("| `{name}` |")), "missing {name}");
            }
        }
    }
    let mut remainder = readme;
    for heading in [
        "# ricemath-fluid-channel",
        "## What you can compute",
        "## Install and compute Manning discharge",
        "## Find a function",
        "## Handle errors and choose input types",
        "## Accuracy and validation",
        "## Citations and licence",
    ] {
        let (_, rest) = remainder.split_once(heading).unwrap_or_default();
        assert!(!rest.is_empty(), "missing or out-of-order {heading}");
        remainder = rest;
    }
}

#[test]
fn readme_rust_blocks_match_executable_examples() {
    // Given the README, when extracting Rust blocks, then each body matches its test.
    let readme = include_str!("../README.md");
    let source = include_str!("doc_examples.rs");
    let mut count = 0;
    for block in readme.split("```rust\n").skip(1) {
        let body = block.split("```").next().unwrap_or_default();
        let indented = body
            .lines()
            .map(|line| {
                if line.is_empty() {
                    String::new()
                } else {
                    format!("    {line}")
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        assert!(
            source.contains(&indented),
            "README example differs from its test"
        );
        assert_eq!(body.lines().count(), 10);
        count += 1;
    }
    assert_eq!(count, 1);
}

fn metadata_strings<'a>(text: &'a str, key: &str) -> Vec<&'a str> {
    let assignment = text
        .lines()
        .find(|line| line.starts_with(&format!("{key} = ")));
    let start = assignment.and_then(|line| text.find(line));
    let value = start
        .and_then(|offset| text.get(offset..))
        .and_then(|rest| rest.split_once('='))
        .map_or("", |(_, rest)| rest.trim_start());
    let end = if value.starts_with('[') { ']' } else { '\n' };
    value
        .split(end)
        .next()
        .unwrap_or_default()
        .split('"')
        .skip(1)
        .step_by(2)
        .collect()
}

#[test]
fn package_and_repository_search_metadata() {
    // Given both metadata files, when inspecting search fields, then limits and slugs hold.
    let package = include_str!("../Cargo.toml");
    let metadata = include_str!("../docs/metadata.toml");
    for (text, limit) in [(package, 200), (metadata, 350)] {
        let descriptions = metadata_strings(text, "description");
        assert_eq!(descriptions.len(), 1);
        assert!(
            descriptions
                .iter()
                .all(|value| !value.is_empty() && value.len() <= limit)
        );
    }
    for (text, key, limit) in [(package, "keywords", 5), (metadata, "topics", 20)] {
        let values = metadata_strings(text, key);
        assert!(!values.is_empty() && values.len() <= limit);
        assert!(values.iter().all(|value| {
            !value.is_empty()
                && value
                    .bytes()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
        }));
    }
    let categories = metadata_strings(package, "categories");
    assert!(
        !categories.is_empty()
            && categories
                .iter()
                .all(|value| ["science", "mathematics", "no-std"].contains(value))
    );
    assert!((10..=20).contains(&metadata_strings(metadata, "search_phrases").len()));
}

#[test]
fn first_four_guides_have_sections_and_executable_blocks() {
    // Given the first four tasks, when reading their guides, then sections and tested blocks exist.
    let source = include_str!("doc_examples.rs");
    for page in [
        "channel-section-geometry",
        "froude-number-and-critical-depth",
        "manning-chezy-discharge-and-normal-depth",
        "specific-energy-and-alternate-depth",
    ] {
        let path = format!("{}/docs/guide/{page}.md", env!("CARGO_MANIFEST_DIR"));
        let guide = std::fs::read_to_string(path).expect("guide exists");
        assert!(guide.lines().count() <= 70, "{page} exceeds 70 lines");
        for heading in [
            "## Compute",
            "## Inputs",
            "## Handle errors",
            "## Accuracy",
            "## Pitfalls",
            "## Related",
        ] {
            assert!(guide.contains(heading), "{page} missing {heading}");
        }
        let mut count = 0;
        for block in guide.split("```rust\n").skip(1) {
            let body = block.split_once("```").expect("closed Rust block").0;
            let indented = body
                .lines()
                .map(|line| {
                    if line.is_empty() {
                        String::new()
                    } else {
                        format!("    {line}")
                    }
                })
                .collect::<Vec<_>>()
                .join("\n");
            count += 1;
            let name = format!("fn {}_block_{count}()", page.replace('-', "_"));
            let test = source.split_once(&name).expect("named example test").1;
            assert!(
                test.split("\n}\n")
                    .next()
                    .unwrap_or_default()
                    .contains(&indented),
                "{page} block differs from test"
            );
        }
        assert_eq!(count, 1, "{page} needs one complete example");
    }
}

#[test]
fn channel_section_geometry_block_1() -> Result<(), ricemath_fluid_channel::Error> {
    use ricemath_fluid_channel::{
        Error, Section, centroid_depth, flow_area, hydraulic_radius, top_width, wetted_perimeter,
    };

    let section = Section::Rectangular { width: 3.0_f64 }; // m
    let depth = 1.0; // m above the invert
    let area = flow_area(section, depth)?;
    let perimeter = wetted_perimeter(section, depth)?;
    let width = top_width(section, depth)?;
    let radius = hydraulic_radius(section, depth)?;
    let centroid = centroid_depth(section, depth)?;
    println!("A={area} m^2, P={perimeter} m, T={width} m, R={radius} m, centroid={centroid} m");
    assert_eq!(area, 3.0);
    assert_eq!(radius, area / perimeter);
    Ok::<(), Error>(())
}

#[test]
fn froude_number_and_critical_depth_block_1() -> Result<(), ricemath_fluid_channel::Error> {
    use ricemath_fluid_channel::{Error, Section, critical_depth, froude_number};

    let section = Section::Rectangular { width: 1.0_f64 }; // m
    let depth = 0.4; // m above the invert
    let discharge = 1.6; // m^3/s
    let g = 10.0; // m/s^2, caller-selected gravity
    let fr = froude_number(section, depth, discharge, g)?;
    let critical = critical_depth(section, discharge, g)?;
    println!("Fr={fr}, critical depth={critical} m");
    assert!((fr - 2.0).abs() < 1e-12);
    assert!((froude_number(section, critical, discharge, g)? - 1.0).abs() < 1e-12);
    Ok::<(), Error>(())
}

#[test]
fn manning_chezy_discharge_and_normal_depth_block_1() -> Result<(), ricemath_fluid_channel::Error> {
    use ricemath_fluid_channel::{
        Error, Section, chezy_discharge, chezy_normal_depth, manning_discharge, normal_depth,
    };
    let section = Section::Rectangular { width: 3.0_f64 }; // m
    let depth = 1.0; // m
    let n = 0.03; // caller's Manning roughness, SI convention
    let slope = 0.001; // dimensionless bed slope
    let k = 1.0; // SI unit factor
    let c = 1.0; // caller's Chezy coefficient, m^(1/2)/s; illustrative only
    let qm = manning_discharge(section, depth, n, slope, k)?;
    let qc = chezy_discharge(section, depth, c, slope)?;
    let ym = normal_depth(section, qm, n, slope, k)?;
    let yc = chezy_normal_depth(section, qc, c, slope)?;
    println!("Manning Q={qm} m^3/s, y={ym} m; Chezy Q={qc} m^3/s, y={yc} m");
    assert!((ym - depth).abs() < 1e-12);
    assert!((yc - depth).abs() < 1e-12);
    Ok::<(), Error>(())
}

#[test]
fn specific_energy_and_alternate_depth_block_1() -> Result<(), ricemath_fluid_channel::Error> {
    use ricemath_fluid_channel::{Error, Section, alternate_depth, specific_energy};

    let section = Section::Rectangular { width: 1.0_f64 }; // m
    let depth = 1.0; // m above the invert
    let discharge = 4.0; // m^3/s
    let g = 8.0; // m/s^2, caller-selected gravity
    let energy = specific_energy(section, depth, discharge, g)?;
    let alternate = alternate_depth(section, depth, discharge, g)?;
    println!("Specific energy={energy} m, alternate depth={alternate} m");
    assert!((specific_energy(section, alternate, discharge, g)? - energy).abs() < 1e-12);
    assert!(alternate > depth);
    Ok::<(), Error>(())
}

#[test]
fn readme_task_groups_have_indexed_guides() {
    // Given README tasks, when opening the index, then every task has a linked guide.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let index = std::fs::read_to_string(root.join("docs/guide/index.md")).expect("guide index");
    assert!(index.contains("## Which function do I need?"));
    let readme = include_str!("../README.md");
    let tasks = readme
        .split("## What you can compute")
        .nth(1)
        .and_then(|s| s.split("## Install").next())
        .expect("README tasks");
    let mut count = 0;
    for line in tasks.lines().filter(|line| line.starts_with("- [")) {
        let target = line.split_once("](docs/guide/").expect("task guide link").1;
        let page = target.split(')').next().expect("guide target");
        assert!(
            root.join("docs/guide").join(page).is_file(),
            "missing {page}"
        );
        assert!(index.contains(&format!("]({page})")), "unindexed {page}");
        count += 1;
    }
    assert_eq!(count, 8);
}

#[test]
fn readme_and_guide_links_resolve_and_rust_blocks_run() {
    // Given README and all guides, when checking links and examples, then files and named tests exist.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut pages = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guide")).expect("guide directory") {
        let path = entry.expect("guide entry").path();
        if path.extension().is_some_and(|ext| ext == "md") {
            pages.push(path);
        }
    }
    let source = include_str!("doc_examples.rs");
    for page in pages {
        let document = std::fs::read_to_string(&page).expect("documentation page");
        for link in document.split("](").skip(1) {
            let target = link.split(')').next().expect("link target");
            assert!(!target.contains("://"), "external link: {target}");
            let file = target.split('#').next().expect("file target");
            let resolved = page
                .parent()
                .expect("page directory")
                .join(file)
                .canonicalize()
                .expect("link resolves");
            assert!(
                resolved.starts_with(root),
                "link leaves repository: {target}"
            );
        }
        for (i, block) in document.split("```rust\n").skip(1).enumerate() {
            let body = block.split_once("```").expect("closed Rust block").0;
            let indented = body
                .lines()
                .map(|line| {
                    if line.is_empty() {
                        String::new()
                    } else {
                        format!("    {line}")
                    }
                })
                .collect::<Vec<_>>()
                .join("\n");
            let stem = page
                .file_stem()
                .and_then(|s| s.to_str())
                .expect("page name");
            let name = if stem == "README" {
                "readme_quick_start".to_owned()
            } else {
                stem.replace('-', "_")
            };
            let signature = format!("fn {name}_block_{}()", i + 1);
            let test = source
                .split_once(&signature)
                .expect("named executable example")
                .1;
            assert!(
                test.split("\n}\n")
                    .next()
                    .expect("test body")
                    .contains(&indented),
                "example differs from test: {}",
                page.display()
            );
        }
    }
}

#[test]
fn hydraulic_jump_sequent_depth_and_head_loss_block_1() -> Result<(), ricemath_fluid_channel::Error>
{
    use ricemath_fluid_channel::{Error, Section, jump_head_loss, sequent_depth, specific_force};

    let section = Section::Rectangular { width: 1.0_f64 }; // m
    let depth = 1.0; // m, supercritical approach depth
    let discharge = 2.0; // m^3/s
    let g = 1.0; // m/s^2, illustrative caller-selected gravity
    let sequent = sequent_depth(section, depth, discharge, g)?;
    let loss = jump_head_loss(section, depth, discharge, g)?;
    let momentum = specific_force(section, depth, discharge, g)?;
    assert!(sequent > depth && loss > 0.0);
    assert!((specific_force(section, sequent, discharge, g)? - momentum).abs() < 1e-12);
    Ok::<(), Error>(())
}

#[test]
fn gradually_varied_flow_direct_and_standard_step_block_1()
-> Result<(), ricemath_fluid_channel::Error> {
    use ricemath_fluid_channel::{
        Error, Section, direct_step_length, friction_slope, gvf_slope, standard_step_depth,
    };

    let section = Section::Rectangular { width: 3.0_f64 }; // m
    let (q, n, slope, k, g) = (1.0, 0.013, 0.001, 1.0, 9.80665); // SI
    let sf = friction_slope(section, 1.0, q, n, k)?;
    let gradient = gvf_slope(section, 1.0, q, n, slope, k, g)?;
    let distance = direct_step_length(section, q, n, slope, k, g, [1.0, 1.1], 64)?;
    let upstream = standard_step_depth(section, q, n, slope, k, g, 1.0, 10.0)?;
    assert!(sf > 0.0 && gradient > 0.0 && distance > 0.0);
    assert!(upstream > 0.0 && upstream < 1.0);
    Ok::<(), Error>(())
}

#[test]
fn weir_discharge_and_head_block_1() -> Result<(), ricemath_fluid_channel::Error> {
    use ricemath_fluid_channel::{
        Error, broad_crested_weir_discharge, rectangular_weir_discharge, rectangular_weir_head,
        v_notch_weir_discharge,
    };

    let (width, head, cd, g) = (3.0_f64, 0.5, 1.0, 9.80665); // m, m, dimensionless, m/s^2
    let rectangular = rectangular_weir_discharge(width, head, cd, g)?;
    let broad = broad_crested_weir_discharge(width, head, cd, g)?;
    let notch = v_notch_weir_discharge(core::f64::consts::FRAC_PI_2, head, cd, g)?;
    let recovered = rectangular_weir_head(width, rectangular, cd, g)?;
    assert!(rectangular > 0.0 && broad > 0.0 && notch > 0.0);
    assert!((recovered - head).abs() < 1e-12);
    assert_eq!(rectangular_weir_discharge(width, 0.0, cd, g)?, 0.0);
    Ok::<(), Error>(())
}

#[test]
fn culvert_outlet_control_headwater_block_1() -> Result<(), ricemath_fluid_channel::Error> {
    use ricemath_fluid_channel::{
        Barrel, Culvert, Error, culvert_full_flow_loss, culvert_outlet_control_headwater,
    };

    let culvert = Culvert {
        barrel: Barrel::Box {
            span: 2.0_f64,
            rise: 2.0,
        }, // m
        length: 8.0,        // m
        n: 0.013,           // illustrative caller-supplied Manning roughness, SI convention
        entrance_loss: 0.5, // illustrative dimensionless coefficient
    };
    let (q, k, g, outlet_depth, slope) = (4.0, 1.0, 10.0, 2.0, 0.001); // SI
    let loss = culvert_full_flow_loss(culvert, q, k, g)?;
    let headwater = culvert_outlet_control_headwater(culvert, q, k, g, outlet_depth, slope)?;
    assert!(loss > 0.0);
    assert!((headwater - (outlet_depth + loss - culvert.length * slope)).abs() < 1e-12);
    Ok::<(), Error>(())
}
