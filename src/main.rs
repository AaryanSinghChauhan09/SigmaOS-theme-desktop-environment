//! SigmaOS-theme-desktop-environment — shell theme CLI.
//!
//! Commands:
//!   variants                     list ShellVariant options
//!   show <variant> [opts]        theme summary
//!   css <variant> [opts]         emit generated CSS
//!
//! Opts: --name N --height PX --opacity PCT --radius PX
//!       --position top|bottom|left|right --accent #hex
//!       --no-workspace-names

use sigmaos_theme_desktop_environment::{PanelPosition, ShellThemeConfig, ShellVariant};
use std::process::ExitCode;

fn variant(s: &str) -> Option<ShellVariant> {
    Some(match s.to_lowercase().as_str() {
        "mocha" | "mochadark" => ShellVariant::MochaDark,
        "latte" | "lattelight" => ShellVariant::LatteLight,
        "contrast" | "highcontrast" => ShellVariant::HighContrast,
        _ => return None,
    })
}

fn build(args: &[String]) -> Result<ShellThemeConfig, String> {
    let v = args.first().and_then(|s| variant(s)).ok_or("bad variant")?;
    let mut t = ShellThemeConfig {
        variant: v,
        ..Default::default()
    };
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--name" => {
                if let Some(v) = args.get(i + 1) {
                    t.name = v.clone();
                }
                i += 2;
            }
            "--height" => {
                if let Some(h) = args.get(i + 1).and_then(|s| s.parse().ok()) {
                    t.set_panel_height(h).map_err(|e| e.to_string())?;
                }
                i += 2;
            }
            "--opacity" => {
                if let Some(o) = args.get(i + 1).and_then(|s| s.parse().ok()) {
                    t.set_opacity(o).map_err(|e| e.to_string())?;
                }
                i += 2;
            }
            "--radius" => {
                if let Some(r) = args.get(i + 1).and_then(|s| s.parse().ok()) {
                    t.set_border_radius(r).map_err(|e| e.to_string())?;
                }
                i += 2;
            }
            "--position" => {
                if let Some(p) = args.get(i + 1) {
                    t.panel_position = match p.as_str() {
                        "top" => PanelPosition::Top,
                        "bottom" => PanelPosition::Bottom,
                        "left" => PanelPosition::Left,
                        "right" => PanelPosition::Right,
                        _ => t.panel_position,
                    };
                }
                i += 2;
            }
            "--accent" => {
                if let Some(a) = args.get(i + 1) {
                    t.accent_color = a.clone();
                }
                i += 2;
            }
            "--no-workspace-names" => {
                t.show_workspace_names = false;
                i += 1;
            }
            _ => i += 1,
        }
    }
    Ok(t)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("usage: theme-desktop-environment variants | show|css <variant> [opts]");
        return ExitCode::from(2);
    }
    let fail = |e: String| {
        eprintln!("error: {e}");
        ExitCode::FAILURE
    };
    match args[0].as_str() {
        "variants" => {
            for (n, v) in [
                ("mocha", ShellVariant::MochaDark),
                ("latte", ShellVariant::LatteLight),
                ("contrast", ShellVariant::HighContrast),
            ] {
                println!("{n:<10} {:?}", v);
            }
            ExitCode::SUCCESS
        }
        "show" | "css" => match build(&args[1..]) {
            Ok(t) => {
                if args[0] == "css" {
                    print!("{}", t.generate_css());
                } else {
                    println!(
                        "name={} variant={:?} pos={:?} h={}px op={}{} accent={}",
                        t.name,
                        t.variant,
                        t.panel_position,
                        t.panel_height_px,
                        t.panel_opacity_pct,
                        if t.show_workspace_names {
                            ""
                        } else {
                            " no-ws-names"
                        },
                        t.accent_color
                    );
                }
                ExitCode::SUCCESS
            }
            Err(e) => fail(e),
        },
        _ => {
            eprintln!("unknown command: {}", args[0]);
            ExitCode::from(2)
        }
    }
}
