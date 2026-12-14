//! Executable README examples and documentation acceptance checks.

#[test]
fn readme_sections_and_root_function_index() {
    // Given the root exports, when reading the README, then every function has an index row and a section.
    let readme = include_str!("../README.md");
    let root = include_str!("../src/lib.rs");
    for export in root.split("pub use ").skip(1) {
        let declaration = export.split(';').next().unwrap_or_default();
        let names = declaration.split("::").last().unwrap_or_default();
        for name in names.split(|c: char| !c.is_ascii_alphanumeric() && c != '_') {
            if name.chars().next().is_some_and(|c| c.is_ascii_lowercase()) {
                assert!(
                    readme.contains(&format!("| [`{name}`](#{name}) |")),
                    "missing index row {name}"
                );
                assert!(
                    readme.lines().any(|line| line == format!("### `{name}`")),
                    "missing section {name}"
                );
            }
        }
    }
    let mut remainder = readme;
    for heading in [
        "# ricemath-fluid-channel",
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ] {
        let (_, rest) = remainder.split_once(heading).unwrap_or_default();
        assert!(!rest.is_empty(), "missing or out-of-order {heading}");
        remainder = rest;
    }
}

#[test]
fn readme_rust_blocks_match_executable_examples() {
    // Given the README, when extracting Rust blocks, then each program is in its test and has an output block.
    let readme = include_str!("../README.md");
    let source = include_str!("doc_examples.rs");
    let mut count = 0;
    for block in readme.split("```rust\n").skip(1) {
        let (body, rest) = block.split_once("```\n").unwrap_or_default();
        if !body.contains("fn main()") {
            continue;
        }
        let indented = body
            .replace("fn main()", "pub(crate) fn main()")
            .lines()
            .map(|line| {
                if line.is_empty() {
                    String::new()
                } else {
                    format!("        {line}")
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        assert!(
            source.contains(&indented),
            "README example differs from its test"
        );
        assert!(
            rest.trim_start().starts_with("```text\n"),
            "no output block after example {count}"
        );
        count += 1;
    }
    assert_eq!(source.matches("fn readme_example_").count(), count);
    assert!(count >= 55, "examples: {count}");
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
fn all_guides_have_sections_and_executable_blocks() {
    // Given every task guide, when reading it, then sections and named executable blocks exist.
    let source = include_str!("doc_examples.rs");
    for page in [
        "channel-section-geometry",
        "froude-number-and-critical-depth",
        "manning-chezy-discharge-and-normal-depth",
        "specific-energy-and-alternate-depth",
        "hydraulic-jump-sequent-depth-and-head-loss",
        "gradually-varied-flow-direct-and-standard-step",
        "weir-discharge-and-head",
        "culvert-outlet-control-headwater",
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
        .split("## What you can calculate")
        .nth(1)
        .and_then(|s| s.split("\n## ").next())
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
fn readme_and_guide_links_resolve() {
    // Given README and all guides, when following links, then targets exist inside the repository.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut pages = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guide")).expect("guide directory") {
        let path = entry.expect("guide entry").path();
        if path.extension().is_some_and(|ext| ext == "md") {
            pages.push(path);
        }
    }
    for page in pages {
        let document = std::fs::read_to_string(&page).expect("documentation page");
        for link in document.split("](").skip(1) {
            let target = link.split(')').next().expect("link target");
            let home = "https://github.com/ricemath/ricemath-fluid-channel/blob/main/";
            let local = target
                .strip_prefix(home)
                .map(|rest| format!("{}/{rest}", root.display()));
            if target.contains("://") && local.is_none() {
                continue;
            }
            let target = local.as_deref().unwrap_or(target);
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
    }
}

#[test]
fn hydraulic_jump_sequent_depth_and_head_loss_block_1() -> Result<(), ricemath_fluid_channel::Error>
{
    use ricemath_fluid_channel::{Error, Section, jump_head_loss, sequent_depth, specific_force};

    let section = Section::Rectangular { width: 1.0_f64 }; // m
    let (depth, discharge, g) = (1.0, 2.0, 1.0); // m, m^3/s, m/s^2; illustrative gravity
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

// BEGIN GENERATED README PROGRAMS

/// The README programs run here. `println!` writes to a buffer, so a test can compare it.
mod readme_programs {
    use std::cell::RefCell;

    thread_local! {
        pub(crate) static OUT: RefCell<String> = const { RefCell::new(String::new()) };
    }

    macro_rules! println {
        ($($arg:tt)*) => {
            crate::readme_programs::OUT.with(|out| {
                let mut out = out.borrow_mut();
                out.push_str(&format!($($arg)*));
                out.push('\n');
            })
        };
    }

    pub(crate) fn take() -> String {
        OUT.with(|out| std::mem::take(&mut *out.borrow_mut()))
    }

    /// The printed result that follows the `index`-th Rust block of the README.
    pub(crate) fn expected(index: usize) -> String {
        let readme = include_str!("../README.md");
        let block = readme.split("```rust\n").nth(index + 1).expect("README block");
        let after = block.split_once("```text\n").expect("output block").1;
        after.split("```").next().unwrap_or_default().to_string()
    }

    pub(crate) mod p0 {
        use ricemath_fluid_channel::{Error, Section, manning_discharge, normal_depth};

        pub(crate) fn main() -> Result<(), Error> {
            let section = Section::Rectangular { width: 3.0_f64 };
            let depth = 1.0;
            let discharge = manning_discharge(section, depth, 0.03, 0.001, 1.0)?;
            let recovered = normal_depth(section, discharge, 0.03, 0.001, 1.0)?;
            println!("discharge = {discharge} m^3/s");
            println!("normal depth = {recovered} m");
            Ok(())
        }
    }

    pub(crate) mod p1 {
        use ricemath_fluid_channel::{Error, Section, normal_depth};

        pub(crate) fn main() -> Result<(), Error> {
            let section = Section::Rectangular { width: 3.0_f64 };
            match normal_depth(section, 3.0, 0.03, 0.0, 1.0) {
                Ok(depth) => println!("normal depth = {depth} m"),
                Err(error) => println!("error: {error}"),
            }
            Ok(())
        }
    }

    pub(crate) mod p2 {
        use ricemath_fluid_channel::{Error, Section, flow_area};

        pub(crate) fn main() -> Result<(), Error> {
            let section = Section::Trapezoidal {
                bottom_width: 2.0_f64,
                side_slope: 1.5,
            };
            let area = flow_area(section, 1.2)?;
            println!("{area}");
            Ok(())
        }
    }

    pub(crate) mod p3 {
        use ricemath_fluid_channel::{Error, Section, wetted_perimeter};

        pub(crate) fn main() -> Result<(), Error> {
            let section = Section::Trapezoidal {
                bottom_width: 2.0_f64,
                side_slope: 1.5,
            };
            let perimeter = wetted_perimeter(section, 1.2)?;
            println!("{perimeter}");
            Ok(())
        }
    }

    pub(crate) mod p4 {
        use ricemath_fluid_channel::{Error, Section, top_width};

        pub(crate) fn main() -> Result<(), Error> {
            let section = Section::Trapezoidal {
                bottom_width: 2.0_f64,
                side_slope: 1.5,
            };
            let width = top_width(section, 1.2)?;
            println!("{width}");
            Ok(())
        }
    }

    pub(crate) mod p5 {
        use ricemath_fluid_channel::{Error, Section, hydraulic_radius};

        pub(crate) fn main() -> Result<(), Error> {
            let section = Section::Trapezoidal {
                bottom_width: 2.0_f64,
                side_slope: 1.5,
            };
            let radius = hydraulic_radius(section, 1.2)?;
            println!("{radius}");
            Ok(())
        }
    }

    pub(crate) mod p6 {
        use ricemath_fluid_channel::{Error, Section, centroid_depth};

        pub(crate) fn main() -> Result<(), Error> {
            let section = Section::Trapezoidal {
                bottom_width: 2.0_f64,
                side_slope: 1.5,
            };
            let centroid = centroid_depth(section, 1.2)?;
            println!("{centroid}");
            Ok(())
        }
    }

    pub(crate) mod p7 {
        use ricemath_fluid_channel::{Error, Section, froude_number};

        pub(crate) fn main() -> Result<(), Error> {
            let section = Section::Rectangular { width: 3.0_f64 };
            let g = 9.80665_f64;
            let froude = froude_number(section, 1.0, 3.0, g)?;
            println!("{froude}");
            Ok(())
        }
    }

    pub(crate) mod p8 {
        use ricemath_fluid_channel::{Error, Section, critical_depth};

        pub(crate) fn main() -> Result<(), Error> {
            let section = Section::Rectangular { width: 3.0_f64 };
            let g = 9.80665_f64;
            let depth = critical_depth(section, 3.0, g)?;
            println!("{depth}");
            Ok(())
        }
    }

    pub(crate) mod p9 {
        use ricemath_fluid_channel::{Error, Section, manning_discharge};

        pub(crate) fn main() -> Result<(), Error> {
            let section = Section::Rectangular { width: 3.0_f64 };
            let discharge = manning_discharge(section, 1.0, 0.03, 0.001, 1.0)?;
            println!("{discharge}");
            Ok(())
        }
    }

    pub(crate) mod p10 {
        use ricemath_fluid_channel::{Error, Section, chezy_discharge};

        pub(crate) fn main() -> Result<(), Error> {
            let section = Section::Rectangular { width: 3.0_f64 };
            let discharge = chezy_discharge(section, 1.0, 40.0, 0.001)?;
            println!("{discharge}");
            Ok(())
        }
    }

    pub(crate) mod p11 {
        use ricemath_fluid_channel::{Error, Section, critical_slope};

        pub(crate) fn main() -> Result<(), Error> {
            let section = Section::Rectangular { width: 3.0_f64 };
            let g = 9.80665_f64;
            let slope = critical_slope(section, 3.0, 0.03, 1.0, g)?;
            println!("{slope}");
            Ok(())
        }
    }

    pub(crate) mod p12 {
        use ricemath_fluid_channel::{Error, Section, manning_roughness};

        pub(crate) fn main() -> Result<(), Error> {
            let section = Section::Rectangular { width: 3.0_f64 };
            let n = manning_roughness(section, 1.0, 2.25, 0.001, 1.0)?;
            println!("{n}");
            Ok(())
        }
    }

    pub(crate) mod p13 {
        use ricemath_fluid_channel::{Error, Section, chezy_coefficient};

        pub(crate) fn main() -> Result<(), Error> {
            let section = Section::Rectangular { width: 3.0_f64 };
            let c = chezy_coefficient(section, 1.0, 3.0, 0.001)?;
            println!("{c}");
            Ok(())
        }
    }

    pub(crate) mod p14 {
        use ricemath_fluid_channel::{Error, Section, mean_boundary_shear_stress};

        pub(crate) fn main() -> Result<(), Error> {
            let section = Section::Rectangular { width: 3.0_f64 };
            let g = 9.80665_f64;
            let stress = mean_boundary_shear_stress(section, 1.0, 0.001, 1000.0, g)?;
            println!("{stress}");
            Ok(())
        }
    }

    pub(crate) mod p15 {
        use ricemath_fluid_channel::{Error, Section, normal_depth};

        pub(crate) fn main() -> Result<(), Error> {
            let section = Section::Rectangular { width: 3.0_f64 };
            let depth = normal_depth(section, 3.0, 0.03, 0.001, 1.0)?;
            println!("{depth}");
            Ok(())
        }
    }

    pub(crate) mod p16 {
        use ricemath_fluid_channel::{Error, Section, chezy_normal_depth};

        pub(crate) fn main() -> Result<(), Error> {
            let section = Section::Rectangular { width: 3.0_f64 };
            let depth = chezy_normal_depth(section, 3.0, 40.0, 0.001)?;
            println!("{depth}");
            Ok(())
        }
    }

    pub(crate) mod p17 {
        use ricemath_fluid_channel::{Error, Section, specific_energy};

        pub(crate) fn main() -> Result<(), Error> {
            let section = Section::Rectangular { width: 3.0_f64 };
            let g = 9.80665_f64;
            let energy = specific_energy(section, 1.0, 3.0, g)?;
            println!("{energy}");
            Ok(())
        }
    }

    pub(crate) mod p18 {
        use ricemath_fluid_channel::{Error, Section, alternate_depth};

        pub(crate) fn main() -> Result<(), Error> {
            let section = Section::Rectangular { width: 3.0_f64 };
            let g = 9.80665_f64;
            let depth = alternate_depth(section, 0.5, 3.0, g)?;
            println!("{depth}");
            Ok(())
        }
    }

    pub(crate) mod p19 {
        use ricemath_fluid_channel::{Error, Section, minimum_specific_energy};

        pub(crate) fn main() -> Result<(), Error> {
            let section = Section::Rectangular { width: 3.0_f64 };
            let g = 9.80665_f64;
            let energy = minimum_specific_energy(section, 3.0, g)?;
            println!("{energy}");
            Ok(())
        }
    }

    pub(crate) mod p20 {
        use ricemath_fluid_channel::{Error, Section, energy_discharge};

        pub(crate) fn main() -> Result<(), Error> {
            let section = Section::Rectangular { width: 3.0_f64 };
            let g = 9.80665_f64;
            let discharge = energy_discharge(section, 1.0, 1.5, g)?;
            println!("{discharge}");
            Ok(())
        }
    }

    pub(crate) mod p21 {
        use ricemath_fluid_channel::{Error, Section, max_discharge_at_energy};

        pub(crate) fn main() -> Result<(), Error> {
            let section = Section::Rectangular { width: 3.0_f64 };
            let g = 9.80665_f64;
            let discharge = max_discharge_at_energy(section, 1.5, g)?;
            println!("{discharge}");
            Ok(())
        }
    }

    pub(crate) mod p22 {
        use ricemath_fluid_channel::{Error, Section, specific_force};

        pub(crate) fn main() -> Result<(), Error> {
            let section = Section::Rectangular { width: 3.0_f64 };
            let g = 9.80665_f64;
            let force = specific_force(section, 0.3, 3.0, g)?;
            println!("{force}");
            Ok(())
        }
    }

    pub(crate) mod p23 {
        use ricemath_fluid_channel::{Error, Section, sequent_depth};

        pub(crate) fn main() -> Result<(), Error> {
            let section = Section::Rectangular { width: 3.0_f64 };
            let g = 9.80665_f64;
            let depth = sequent_depth(section, 0.3, 3.0, g)?;
            println!("{depth}");
            Ok(())
        }
    }

    pub(crate) mod p24 {
        use ricemath_fluid_channel::{Error, Section, jump_head_loss};

        pub(crate) fn main() -> Result<(), Error> {
            let section = Section::Rectangular { width: 3.0_f64 };
            let g = 9.80665_f64;
            let loss = jump_head_loss(section, 0.3, 3.0, g)?;
            println!("{loss}");
            Ok(())
        }
    }

    pub(crate) mod p25 {
        use ricemath_fluid_channel::{Error, Section, friction_slope};

        pub(crate) fn main() -> Result<(), Error> {
            let section = Section::Rectangular { width: 3.0_f64 };
            let slope = friction_slope(section, 1.0, 3.0, 0.03, 1.0)?;
            println!("{slope}");
            Ok(())
        }
    }

    pub(crate) mod p26 {
        use ricemath_fluid_channel::{Error, Section, gvf_slope};

        pub(crate) fn main() -> Result<(), Error> {
            let section = Section::Rectangular { width: 3.0_f64 };
            let g = 9.80665_f64;
            let gradient = gvf_slope(section, 1.0, 3.0, 0.03, 0.001, 1.0, g)?;
            println!("{gradient}");
            Ok(())
        }
    }

    pub(crate) mod p27 {
        use ricemath_fluid_channel::{Error, Section, direct_step_length};

        pub(crate) fn main() -> Result<(), Error> {
            let section = Section::Rectangular { width: 3.0_f64 };
            let g = 9.80665_f64;
            let length = direct_step_length(section, 3.0, 0.03, 0.001, 1.0, g, [1.5, 1.4], 5)?;
            println!("{length}");
            Ok(())
        }
    }

    pub(crate) mod p28 {
        use ricemath_fluid_channel::{Error, Section, profile_class};

        pub(crate) fn main() -> Result<(), Error> {
            let section = Section::Rectangular { width: 3.0_f64 };
            let g = 9.80665_f64;
            let class = profile_class(section, 1.0, 3.0, 0.03, 0.001, 1.0, g)?;
            println!("{class:?}");
            Ok(())
        }
    }

    pub(crate) mod p29 {
        use ricemath_fluid_channel::{Error, Section, standard_step_depth};

        pub(crate) fn main() -> Result<(), Error> {
            let section = Section::Rectangular { width: 3.0_f64 };
            let g = 9.80665_f64;
            let depth = standard_step_depth(section, 3.0, 0.03, 0.001, 1.0, g, 1.0, 50.0)?;
            println!("{depth}");
            Ok(())
        }
    }

    pub(crate) mod p30 {
        use ricemath_fluid_channel::{Error, Section, standard_step_profile, step::Reach};

        pub(crate) fn main() -> Result<(), Error> {
            let section = Section::Rectangular { width: 3.0_f64 };
            let reach = Reach {
                discharge: 3.0,
                n: 0.03,
                slope: 0.001,
                k: 1.0,
                g: 9.80665,
            };
            let stations = [50.0, 100.0, 150.0];
            let mut depths = [0.0; 3];
            standard_step_profile(section, reach, 1.0, &stations, &mut depths)?;
            println!("{depths:?}");
            Ok(())
        }
    }

    pub(crate) mod p31 {
        use ricemath_fluid_channel::{Error, rectangular_weir_discharge};

        pub(crate) fn main() -> Result<(), Error> {
            let g = 9.80665_f64;
            let discharge = rectangular_weir_discharge(2.0_f64, 0.3, 0.62, g)?;
            println!("{discharge}");
            Ok(())
        }
    }

    pub(crate) mod p32 {
        use ricemath_fluid_channel::{Error, v_notch_weir_discharge};

        pub(crate) fn main() -> Result<(), Error> {
            let angle = core::f64::consts::FRAC_PI_2;
            let g = 9.80665_f64;
            let discharge = v_notch_weir_discharge(angle, 0.25, 0.58, g)?;
            println!("{discharge}");
            Ok(())
        }
    }

    pub(crate) mod p33 {
        use ricemath_fluid_channel::{Error, broad_crested_weir_discharge};

        pub(crate) fn main() -> Result<(), Error> {
            let g = 9.80665_f64;
            let discharge = broad_crested_weir_discharge(2.0_f64, 0.4, 0.85, g)?;
            println!("{discharge}");
            Ok(())
        }
    }

    pub(crate) mod p34 {
        use ricemath_fluid_channel::{Error, trapezoidal_weir_discharge};

        pub(crate) fn main() -> Result<(), Error> {
            let g = 9.80665_f64;
            let discharge = trapezoidal_weir_discharge(2.0_f64, 0.25, 0.3, 0.62, g)?;
            println!("{discharge}");
            Ok(())
        }
    }

    pub(crate) mod p35 {
        use ricemath_fluid_channel::{Error, rectangular_weir_head};

        pub(crate) fn main() -> Result<(), Error> {
            let g = 9.80665_f64;
            let head = rectangular_weir_head(2.0_f64, 0.3, 0.62, g)?;
            println!("{head}");
            Ok(())
        }
    }

    pub(crate) mod p36 {
        use ricemath_fluid_channel::{Error, v_notch_weir_head};

        pub(crate) fn main() -> Result<(), Error> {
            let angle = core::f64::consts::FRAC_PI_2;
            let g = 9.80665_f64;
            let head = v_notch_weir_head(angle, 0.05, 0.58, g)?;
            println!("{head}");
            Ok(())
        }
    }

    pub(crate) mod p37 {
        use ricemath_fluid_channel::{Error, trapezoidal_weir_head};

        pub(crate) fn main() -> Result<(), Error> {
            let g = 9.80665_f64;
            let head = trapezoidal_weir_head(2.0_f64, 0.25, 0.3, 0.62, g)?;
            println!("{head}");
            Ok(())
        }
    }

    pub(crate) mod p38 {
        use ricemath_fluid_channel::{Barrel, Culvert, Error, culvert_full_flow_loss};

        pub(crate) fn main() -> Result<(), Error> {
            let culvert = Culvert {
                barrel: Barrel::Circular { diameter: 1.2_f64 },
                length: 30.0,
                n: 0.013,
                entrance_loss: 0.5,
            };
            let g = 9.80665_f64;
            let loss = culvert_full_flow_loss(culvert, 1.5, 1.0, g)?;
            println!("{loss}");
            Ok(())
        }
    }

    pub(crate) mod p39 {
        use ricemath_fluid_channel::{Barrel, Culvert, Error, culvert_outlet_control_headwater};

        pub(crate) fn main() -> Result<(), Error> {
            let culvert = Culvert {
                barrel: Barrel::Circular { diameter: 1.2_f64 },
                length: 30.0,
                n: 0.013,
                entrance_loss: 0.5,
            };
            let g = 9.80665_f64;
            let headwater = culvert_outlet_control_headwater(culvert, 1.5, 1.0, g, 0.6, 0.01)?;
            println!("{headwater}");
            Ok(())
        }
    }

    pub(crate) mod p40 {
        use ricemath_fluid_channel::{Barrel, Culvert, Error, culvert_full_flow_discharge};

        pub(crate) fn main() -> Result<(), Error> {
            let culvert = Culvert {
                barrel: Barrel::Circular { diameter: 1.2_f64 },
                length: 30.0,
                n: 0.013,
                entrance_loss: 0.5,
            };
            let g = 9.80665_f64;
            let discharge = culvert_full_flow_discharge(culvert, 0.5, 1.0, g)?;
            println!("{discharge}");
            Ok(())
        }
    }

    pub(crate) mod p41 {
        use ricemath_fluid_channel::{Barrel, Culvert, Error, culvert_outlet_control_discharge};

        pub(crate) fn main() -> Result<(), Error> {
            let culvert = Culvert {
                barrel: Barrel::Circular { diameter: 1.2_f64 },
                length: 30.0,
                n: 0.013,
                entrance_loss: 0.5,
            };
            let g = 9.80665_f64;
            let discharge = culvert_outlet_control_discharge(culvert, 2.0, 1.0, g, 0.6, 0.01)?;
            println!("{discharge}");
            Ok(())
        }
    }

    pub(crate) mod p42 {
        use ricemath_fluid_channel::{Error, Float};

        pub(crate) fn main() -> Result<(), Error> {
            let x: f32 = Float::from_f64(0.1);
            println!("{x}");
            Ok(())
        }
    }

    pub(crate) mod p43 {
        use ricemath_fluid_channel::{Error, Float};

        pub(crate) fn main() -> Result<(), Error> {
            let x = Float::to_f64(0.5_f32);
            println!("{x}");
            Ok(())
        }
    }

    pub(crate) mod p44 {
        use ricemath_fluid_channel::{Error, Float};

        pub(crate) fn main() -> Result<(), Error> {
            let x = Float::abs(-2.5_f64);
            println!("{x}");
            Ok(())
        }
    }

    pub(crate) mod p45 {
        use ricemath_fluid_channel::{Error, Float};

        pub(crate) fn main() -> Result<(), Error> {
            let x = Float::min(2.0_f64, 3.0);
            println!("{x}");
            Ok(())
        }
    }

    pub(crate) mod p46 {
        use ricemath_fluid_channel::{Error, Float};

        pub(crate) fn main() -> Result<(), Error> {
            let x = Float::max(2.0_f64, 3.0);
            println!("{x}");
            Ok(())
        }
    }

    pub(crate) mod p47 {
        use ricemath_fluid_channel::{Error, Float};

        pub(crate) fn main() -> Result<(), Error> {
            let x = Float::sqrt(2.0_f64);
            println!("{x}");
            Ok(())
        }
    }

    pub(crate) mod p48 {
        use ricemath_fluid_channel::{Error, Float};

        pub(crate) fn main() -> Result<(), Error> {
            let x = Float::cbrt(27.0_f64);
            println!("{x}");
            Ok(())
        }
    }

    pub(crate) mod p49 {
        use ricemath_fluid_channel::{Error, Float};

        pub(crate) fn main() -> Result<(), Error> {
            let x = Float::powf(2.0_f64, 0.5);
            println!("{x}");
            Ok(())
        }
    }

    pub(crate) mod p50 {
        use ricemath_fluid_channel::{Error, Float};

        pub(crate) fn main() -> Result<(), Error> {
            let x = Float::asin(0.5_f64);
            println!("{x}");
            Ok(())
        }
    }

    pub(crate) mod p51 {
        use ricemath_fluid_channel::{Error, Float};

        pub(crate) fn main() -> Result<(), Error> {
            let x = Float::tan(0.5_f64);
            println!("{x}");
            Ok(())
        }
    }

    pub(crate) mod p52 {
        use ricemath_fluid_channel::{Error, Float};

        pub(crate) fn main() -> Result<(), Error> {
            let x = Float::hypot(3.0_f64, 4.0);
            println!("{x}");
            Ok(())
        }
    }

    pub(crate) mod p53 {
        use ricemath_fluid_channel::{Error, Float};

        pub(crate) fn main() -> Result<(), Error> {
            let x = Float::is_nan(f64::NAN);
            println!("{x}");
            Ok(())
        }
    }

    pub(crate) mod p54 {
        use ricemath_fluid_channel::{Error, Float};

        pub(crate) fn main() -> Result<(), Error> {
            let x = Float::is_finite(f64::INFINITY);
            println!("{x}");
            Ok(())
        }
    }

}

#[test]
fn readme_example_0_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 0, when it runs, then it prints the block that follows it.
    readme_programs::p0::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_0.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(0));
    Ok(())
}

#[test]
fn readme_example_1_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 1, when it runs, then it prints the block that follows it.
    readme_programs::p1::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_1.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(1));
    Ok(())
}

#[test]
fn readme_example_2_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 2, when it runs, then it prints the block that follows it.
    readme_programs::p2::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_2.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(2));
    Ok(())
}

#[test]
fn readme_example_3_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 3, when it runs, then it prints the block that follows it.
    readme_programs::p3::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_3.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(3));
    Ok(())
}

#[test]
fn readme_example_4_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 4, when it runs, then it prints the block that follows it.
    readme_programs::p4::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_4.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(4));
    Ok(())
}

#[test]
fn readme_example_5_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 5, when it runs, then it prints the block that follows it.
    readme_programs::p5::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_5.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(5));
    Ok(())
}

#[test]
fn readme_example_6_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 6, when it runs, then it prints the block that follows it.
    readme_programs::p6::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_6.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(6));
    Ok(())
}

#[test]
fn readme_example_7_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 7, when it runs, then it prints the block that follows it.
    readme_programs::p7::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_7.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(7));
    Ok(())
}

#[test]
fn readme_example_8_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 8, when it runs, then it prints the block that follows it.
    readme_programs::p8::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_8.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(8));
    Ok(())
}

#[test]
fn readme_example_9_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 9, when it runs, then it prints the block that follows it.
    readme_programs::p9::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_9.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(9));
    Ok(())
}

#[test]
fn readme_example_10_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 10, when it runs, then it prints the block that follows it.
    readme_programs::p10::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_10.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(10));
    Ok(())
}

#[test]
fn readme_example_11_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 11, when it runs, then it prints the block that follows it.
    readme_programs::p11::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_11.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(11));
    Ok(())
}

#[test]
fn readme_example_12_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 12, when it runs, then it prints the block that follows it.
    readme_programs::p12::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_12.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(12));
    Ok(())
}

#[test]
fn readme_example_13_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 13, when it runs, then it prints the block that follows it.
    readme_programs::p13::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_13.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(13));
    Ok(())
}

#[test]
fn readme_example_14_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 14, when it runs, then it prints the block that follows it.
    readme_programs::p14::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_14.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(14));
    Ok(())
}

#[test]
fn readme_example_15_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 15, when it runs, then it prints the block that follows it.
    readme_programs::p15::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_15.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(15));
    Ok(())
}

#[test]
fn readme_example_16_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 16, when it runs, then it prints the block that follows it.
    readme_programs::p16::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_16.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(16));
    Ok(())
}

#[test]
fn readme_example_17_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 17, when it runs, then it prints the block that follows it.
    readme_programs::p17::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_17.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(17));
    Ok(())
}

#[test]
fn readme_example_18_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 18, when it runs, then it prints the block that follows it.
    readme_programs::p18::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_18.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(18));
    Ok(())
}

#[test]
fn readme_example_19_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 19, when it runs, then it prints the block that follows it.
    readme_programs::p19::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_19.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(19));
    Ok(())
}

#[test]
fn readme_example_20_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 20, when it runs, then it prints the block that follows it.
    readme_programs::p20::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_20.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(20));
    Ok(())
}

#[test]
fn readme_example_21_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 21, when it runs, then it prints the block that follows it.
    readme_programs::p21::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_21.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(21));
    Ok(())
}

#[test]
fn readme_example_22_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 22, when it runs, then it prints the block that follows it.
    readme_programs::p22::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_22.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(22));
    Ok(())
}

#[test]
fn readme_example_23_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 23, when it runs, then it prints the block that follows it.
    readme_programs::p23::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_23.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(23));
    Ok(())
}

#[test]
fn readme_example_24_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 24, when it runs, then it prints the block that follows it.
    readme_programs::p24::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_24.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(24));
    Ok(())
}

#[test]
fn readme_example_25_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 25, when it runs, then it prints the block that follows it.
    readme_programs::p25::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_25.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(25));
    Ok(())
}

#[test]
fn readme_example_26_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 26, when it runs, then it prints the block that follows it.
    readme_programs::p26::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_26.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(26));
    Ok(())
}

#[test]
fn readme_example_27_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 27, when it runs, then it prints the block that follows it.
    readme_programs::p27::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_27.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(27));
    Ok(())
}

#[test]
fn readme_example_28_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 28, when it runs, then it prints the block that follows it.
    readme_programs::p28::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_28.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(28));
    Ok(())
}

#[test]
fn readme_example_29_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 29, when it runs, then it prints the block that follows it.
    readme_programs::p29::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_29.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(29));
    Ok(())
}

#[test]
fn readme_example_30_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 30, when it runs, then it prints the block that follows it.
    readme_programs::p30::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_30.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(30));
    Ok(())
}

#[test]
fn readme_example_31_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 31, when it runs, then it prints the block that follows it.
    readme_programs::p31::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_31.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(31));
    Ok(())
}

#[test]
fn readme_example_32_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 32, when it runs, then it prints the block that follows it.
    readme_programs::p32::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_32.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(32));
    Ok(())
}

#[test]
fn readme_example_33_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 33, when it runs, then it prints the block that follows it.
    readme_programs::p33::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_33.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(33));
    Ok(())
}

#[test]
fn readme_example_34_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 34, when it runs, then it prints the block that follows it.
    readme_programs::p34::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_34.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(34));
    Ok(())
}

#[test]
fn readme_example_35_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 35, when it runs, then it prints the block that follows it.
    readme_programs::p35::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_35.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(35));
    Ok(())
}

#[test]
fn readme_example_36_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 36, when it runs, then it prints the block that follows it.
    readme_programs::p36::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_36.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(36));
    Ok(())
}

#[test]
fn readme_example_37_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 37, when it runs, then it prints the block that follows it.
    readme_programs::p37::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_37.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(37));
    Ok(())
}

#[test]
fn readme_example_38_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 38, when it runs, then it prints the block that follows it.
    readme_programs::p38::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_38.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(38));
    Ok(())
}

#[test]
fn readme_example_39_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 39, when it runs, then it prints the block that follows it.
    readme_programs::p39::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_39.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(39));
    Ok(())
}

#[test]
fn readme_example_40_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 40, when it runs, then it prints the block that follows it.
    readme_programs::p40::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_40.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(40));
    Ok(())
}

#[test]
fn readme_example_41_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 41, when it runs, then it prints the block that follows it.
    readme_programs::p41::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_41.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(41));
    Ok(())
}

#[test]
fn readme_example_42_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 42, when it runs, then it prints the block that follows it.
    readme_programs::p42::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_42.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(42));
    Ok(())
}

#[test]
fn readme_example_43_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 43, when it runs, then it prints the block that follows it.
    readme_programs::p43::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_43.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(43));
    Ok(())
}

#[test]
fn readme_example_44_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 44, when it runs, then it prints the block that follows it.
    readme_programs::p44::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_44.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(44));
    Ok(())
}

#[test]
fn readme_example_45_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 45, when it runs, then it prints the block that follows it.
    readme_programs::p45::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_45.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(45));
    Ok(())
}

#[test]
fn readme_example_46_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 46, when it runs, then it prints the block that follows it.
    readme_programs::p46::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_46.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(46));
    Ok(())
}

#[test]
fn readme_example_47_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 47, when it runs, then it prints the block that follows it.
    readme_programs::p47::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_47.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(47));
    Ok(())
}

#[test]
fn readme_example_48_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 48, when it runs, then it prints the block that follows it.
    readme_programs::p48::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_48.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(48));
    Ok(())
}

#[test]
fn readme_example_49_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 49, when it runs, then it prints the block that follows it.
    readme_programs::p49::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_49.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(49));
    Ok(())
}

#[test]
fn readme_example_50_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 50, when it runs, then it prints the block that follows it.
    readme_programs::p50::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_50.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(50));
    Ok(())
}

#[test]
fn readme_example_51_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 51, when it runs, then it prints the block that follows it.
    readme_programs::p51::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_51.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(51));
    Ok(())
}

#[test]
fn readme_example_52_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 52, when it runs, then it prints the block that follows it.
    readme_programs::p52::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_52.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(52));
    Ok(())
}

#[test]
fn readme_example_53_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 53, when it runs, then it prints the block that follows it.
    readme_programs::p53::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_53.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(53));
    Ok(())
}

#[test]
fn readme_example_54_runs_and_prints_its_result() -> Result<(), ricemath_fluid_channel::Error> {
    // Given README example 54, when it runs, then it prints the block that follows it.
    readme_programs::p54::main()?;
    let printed = readme_programs::take();
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(tmp.join("readme_out_54.txt"), &printed).expect("write");
    assert_eq!(printed, readme_programs::expected(54));
    Ok(())
}
