//! MGRC's links and brand: the home screen shows the company logo and the credit line, the About
//! dialog shows the MGRC brand and the GitHub link, and every Help link command opens its page.

use crate::support::AppHarness as _;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use pdfcraft_engine::links;
use pdfcraft_ui_egui::PdfCraftApp;

fn harness(setup: impl FnOnce(&mut PdfCraftApp) + 'static) -> Harness<'static, PdfCraftApp> {
    let mut h = Harness::builder().with_size(egui::vec2(1400.0, 900.0)).build_eframe(move |cc| {
        crate::support::install_runtime(&cc.egui_ctx);
        {
            let mut app = crate::control::new_app();
            app.set_option(&egui::Context::default(), "language", "en").unwrap();
            setup(&mut app);
            app
        }
    });
    h.run_steps(4);
    h
}

/// The addresses the app asked the runtime to open in the last pass.
fn opened(h: &Harness<'static, PdfCraftApp>) -> Vec<String> {
    h.output()
        .platform_output
        .commands
        .iter()
        .filter_map(|c| match c {
            egui::OutputCommand::OpenUrl(u) => Some(u.url.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn home_screen_shows_the_company_logo_and_the_credit() {
    let mut h = harness(|_| {});
    if let Ok(dir) = std::env::var("MGRC_BRAND_SHOTS") {
        let _gpu = crate::gpu();
        h.run_steps(4);
        h.render().unwrap().save(std::path::Path::new(&dir).join("home.png")).unwrap();
        // The command search, open: its results drop down under the field.
        assert!(h.execute("view.palette"));
        h.run_steps(4);
        h.render().unwrap().save(std::path::Path::new(&dir).join("search.png")).unwrap();
        h.key_press(egui::Key::Escape);
        h.run_steps(3);
    }
    h.get_by_label("Malaysian Genomics Resource Centre");
    h.get_by_label("Developed and maintained by Noor");
    assert!(h.query_by_label("MGRC-PDF on GitHub").is_none(), "the home screen has no GitHub button");
    assert!(h.query_by_label("Discord").is_none() && h.query_by_label("Join our Discord").is_none(), "no Discord link");
}

#[test]
fn the_title_bar_has_no_community_button() {
    let h = harness(|_| {});
    h.get_by_label("Keyboard shortcuts");
    assert!(h.query_by_label("Discord").is_none());
}

#[test]
fn help_commands_open_each_link() {
    for l in links::LINKS {
        let mut h = harness(|_| {});
        assert!(h.execute(l.command), "{}", l.command);
        h.run_steps(1);
        assert!(opened(&h).iter().any(|u| u == l.url), "{} opens {}", l.command, l.url);
        assert_eq!(pdfcraft_engine::commands::command(l.command).unwrap().menu, Some("Help"));
    }
}

/// Runs frames until the node labelled `label` exists and has stopped moving, then returns it. A table row is named by
/// its first cell, so a name may be the row's and its cell's: the first (outer) node is the one returned.
///
/// The About dialog is a modal centred on its own size, and switching tabs changes that size, so
/// for a few frames afterwards the modal grows and recentres and every control in it moves.
fn settled<'a>(h: &'a mut Harness<'static, PdfCraftApp>, label: &'a str) -> egui_kittest::Node<'a> {
    let mut last = None;
    for _ in 0..60 {
        h.run_steps(1);
        let now = h.query_all_by_label(label).next().map(|n| n.rect());
        if now.is_some() && now == last {
            return h.query_all_by_label(label).next().expect("the node was just found");
        }
        last = now;
    }
    panic!("{label:?} never appeared or never stopped moving");
}

#[test]
fn about_dialog_shows_the_brand_the_credit_and_no_credit_tabs() {
    let pdf = b"%PDF-1.7\n1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n2 0 obj << /Type /Pages /Kids [3 0 R] /Count 1 >> endobj\n3 0 obj << /Type /Page /Parent 2 0 R /MediaBox [0 0 200 200] >> endobj\ntrailer << /Root 1 0 R >>\n%%EOF";
    // With a document open, so the home screen's own logo and credit are not on screen.
    let mut h = harness(move |app| {
        app.open_bytes(&egui::Context::default(), "one.pdf", None, pdf.to_vec()).unwrap();
        app.set_option(&egui::Context::default(), "dialog", "about").unwrap();
    });
    settled(&mut h, "Developed and maintained by Noor");
    h.get_by_label("PDF workbench for Malaysian Genomics Resource Centre Berhad.");
    h.get_by_label("Malaysian Genomics Resource Centre");
    if let Ok(dir) = std::env::var("MGRC_BRAND_SHOTS") {
        let _gpu = crate::gpu();
        h.render().unwrap().save(std::path::Path::new(&dir).join("about.png")).unwrap();
    }
    assert!(h.query_by_label("Discord").is_none() && h.query_by_label("Join our Discord").is_none(), "no Discord link");
    // One page: no Contributors or Models tab (MGRC-PDF ships neither list).
    assert!(h.query_by_label("Contributors").is_none() && h.query_by_label("Models").is_none(), "no credit tabs");
    h.get_by_label(&format!("Version {}", env!("CARGO_PKG_VERSION")));
    // The GitHub link opens MGRC-PDF's page.
    h.get_by_label("MGRC-PDF on GitHub").click();
    // The URL goes out in one frame's output, so look after each frame.
    let mut github = false;
    for _ in 0..4 {
        h.run_steps(1);
        github |= opened(&h).iter().any(|u| u == links::GITHUB);
    }
    assert!(github, "the About window's GitHub link opens it");
    h.get_by_label("OK").click();
    h.run_steps(3);
    assert!(h.state().dialogs.open_dialogs().is_empty(), "OK closes About");
}
