//! Native Linux entrypoint based on GPUI's public application and window API.
mod data;
mod geometry;
mod laser;
mod mcp;
mod mill;
mod post;
mod project;
mod render;
mod strategy;
mod surfaces;
mod tooling;
mod turn;
mod types;
mod ui;

use gpui::{App, AppContext, Bounds, TaskExt as _, WindowBounds, WindowOptions, px, size};
use std::{path::PathBuf, process::ExitCode};
use types::Source;

pub struct Options {
    source: Source,
    frame: usize,
    play: bool,
    photon: bool,
    turn: bool,
    new: bool,
    mcp_context: Option<PathBuf>,
}

fn options() -> Result<Option<Options>, String> {
    parse_options(std::env::args_os().skip(1))
}

fn parse_options(
    mut args: impl Iterator<Item = std::ffi::OsString>,
) -> Result<Option<Options>, String> {
    let mut frame_given = false;
    let mut result = Options {
        source: Source::default(),
        frame: 0,
        play: false,
        photon: false,
        turn: false,
        new: false,
        mcp_context: None,
    };
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--help" | "-h") => {
                println!(
                    "CamCraft — просмотр и офлайн-черновики\n\
                     Запуск: camcraft-gpui [файл | --new | --mill | --turn | --photon] [--machine КАТАЛОГ]\n\
                     Без файла и режима открывается мастер нового проекта (--new).\n\
                     Запись: camcraft-gpui <папка записи | posted.json> [--machine КАТАЛОГ] [--frame N] [--play]\n\
                     MCP (только чтение, без окна): camcraft-gpui --mcp-context ФАЙЛ.json\n\n\
                     Проекты: .ccjob. Модели: STL, STEP, OBJ, .camproj. Photon: .photon, .svg и .png."
                );
                return Ok(None);
            }
            Some("--machine") => {
                result.source.machine = Some(PathBuf::from(
                    args.next().ok_or("После --machine нужен каталог")?,
                ))
            }
            Some("--frame") => {
                frame_given = true;
                let value = args
                    .next()
                    .ok_or("После --frame нужно неотрицательное целое число")?;
                result.frame = value
                    .to_str()
                    .and_then(|v| v.parse().ok())
                    .ok_or("После --frame нужно неотрицательное целое число")?;
            }
            Some("--mill") => result.source.demo = true,
            Some("--photon") => result.photon = true,
            Some("--turn") => result.turn = true,
            Some("--new") => result.new = true,
            Some("--mcp-context") if result.mcp_context.is_none() => {
                result.mcp_context = Some(PathBuf::from(
                    args.next().ok_or("После --mcp-context нужен путь к JSON")?,
                ));
            }
            Some("--play") => result.play = true,
            Some(value) if value.starts_with('-') => {
                return Err(format!("Неизвестный параметр: {value}. См. --help."));
            }
            _ if result.source.input.is_none() => result.source.input = Some(PathBuf::from(arg)),
            _ => return Err("Можно открыть только один исходный файл. См. --help.".into()),
        }
    }
    let entries = [
        result.source.demo,
        result.photon,
        result.turn,
        result.new,
        result.mcp_context.is_some(),
        result.source.input.is_some(),
    ];
    match entries.into_iter().filter(|active| *active).count() {
        0 => result.new = true,
        1 => {}
        _ => return Err("Выберите один файл или один режим запуска.".into()),
    }
    if (frame_given || result.play) && !ui::is_recording(&result.source) {
        return Err("Кадр и воспроизведение применяются только к 3D-записи.".into());
    }
    result.photon |= result.source.input.as_deref().is_some_and(is_photon);
    Ok(Some(result))
}

fn is_project(path: &std::path::Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("ccjob"))
}

fn is_photon(path: &std::path::Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| {
            ["photon", "svg", "png"]
                .iter()
                .any(|e| ext.eq_ignore_ascii_case(e))
        })
}

fn main() -> ExitCode {
    let options = match options() {
        Ok(Some(options)) => options,
        Ok(None) => return ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("CamCraft: {error}");
            return ExitCode::FAILURE;
        }
    };
    if let Some(path) = &options.mcp_context {
        return match crate::mcp::serve(path) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("CamCraft: {error}");
                ExitCode::FAILURE
            }
        };
    }
    gpui_platform::application().run(move |cx: &mut App| {
        let available = cx.primary_display().map(|d| d.bounds().size);
        let width = available.map_or(1440., |s| (f32::from(s.width) * 0.96).min(1440.));
        let height = available.map_or(900., |s| (f32::from(s.height) * 0.94).min(900.));
        let bounds = Bounds::centered(None, size(px(width), px(height)), cx);
        cx.open_window(
            WindowOptions {
                titlebar: Some(gpui::TitlebarOptions {
                    title: Some("CamCraft".into()),
                    ..Default::default()
                }),
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            move |window, cx| cx.new(|cx| ui::Desktop::new(options, window, cx)),
        )
        .detach_and_log_err(cx);
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        cx.activate(true);
    });
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::parse_options;

    #[test]
    fn empty_launch_and_machine_only_open_the_same_wizard_as_new() {
        for args in [&[][..], &["--new"], &["--machine", "shop"]] {
            let options = parse_options(args.iter().copied().map(Into::into))
                .unwrap()
                .unwrap();
            assert!(options.new);
            assert!(!options.source.demo && !options.turn && !options.photon);
            assert_eq!(
                options.source.machine.is_some(),
                args.contains(&"--machine")
            );
        }
    }

    #[test]
    fn an_explicit_document_or_mode_never_also_starts_the_wizard() {
        for args in [
            &["part.step"][..],
            &["job.ccjob"],
            &["sheet.svg"],
            &["--mill"],
            &["--turn"],
            &["--photon"],
            &["--mcp-context", "job.json"],
            &["posted.json", "--play", "--frame", "2"],
        ] {
            let options = parse_options(args.iter().copied().map(Into::into))
                .unwrap()
                .unwrap();
            assert!(!options.new, "{args:?}");
        }
    }

    #[test]
    fn conflicting_entries_and_transport_without_a_recording_are_rejected() {
        for args in [
            &["--play"][..],
            &["--machine", "shop", "--play"],
            &["--new", "--frame", "0"],
            &["--turn", "--mill"],
            &["--new", "job.ccjob"],
            &["--mcp-context", "job.json", "--photon"],
            &["a.step", "b.step"],
        ] {
            assert!(
                parse_options(args.iter().copied().map(Into::into)).is_err(),
                "{args:?}"
            );
        }
    }
}
