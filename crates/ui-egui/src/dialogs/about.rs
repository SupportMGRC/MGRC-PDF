//! Help ▸ About: MGRC-PDF's own About window (MGRC-PDF 0.4.1). One page: the MGRC logo, the app's name, version and
//! purpose, the credit line and the GitHub link, with OK. The framework's About dialog also has Contributors and
//! Models tabs (the upstream project's contributor list and the AI models credited in its commits); MGRC-PDF ships
//! neither list, so those tabs would only ever say "No … data was built into this copy".

use craft::behavior::IconId;
use craft::theme::TypeRole;
use craft::ui::buttons::Button;
use craft::ui::contract::{Bind, Show as _, ShowContainer as _, clicked};
use craft::ui::dialog::{DialogId, DialogResult, DialogStack, StackDialog, dialog_id};
use craft::ui::display::{PictureSize, Shade, Text};
use craft::ui::layout_components::Stack;
use craft::ui::list::ThumbSize;
use craft::ui::patterns::form_dialogs::FormDialog;
use craft::ui::sections::{DialogRole, FooterButton};
use egui::Ui;
use serde_json::{Value, json};

use crate::{PdfCraftApp, brand};

/// The hosted About window's key, as Help ▸ About and the control channel's `dialog = about` name it.
const ABOUT_KEY: &str = "help.about";

/// The About window, owned by the dialog host.
pub(crate) struct AboutDialog {
    id: DialogId,
    /// The link the user activated since the last [`AboutDialog::take_link`], once.
    link: Option<String>,
}

impl AboutDialog {
    fn new() -> Self {
        AboutDialog { id: dialog_id(ABOUT_KEY), link: None }
    }

    /// The URL of the link the user activated since the last call, once. The app opens it.
    fn take_link(&mut self) -> Option<String> {
        self.link.take()
    }
}

impl StackDialog for AboutDialog {
    type Result = ();

    fn id(&self) -> DialogId {
        self.id
    }

    fn key(&self) -> Option<&str> {
        Some(ABOUT_KEY)
    }

    fn confirm(&mut self, _: &egui::Context) -> Option<Self::Result> {
        Some(())
    }

    /// The one page has no tab to choose; `tab` reads `about`, as the framework's dialog named its first tab.
    fn json_fields(&self) -> Option<Value> {
        Some(json!({ "tab": "about" }))
    }

    fn show(&mut self, ui: &mut Ui, _: &DialogStack) -> Option<DialogResult<()>> {
        let ok = FooterButton::new(tl!("OK").to_string(), DialogRole::Accept);
        let mut state = ();
        let link = &mut self.link;
        let title = crate::i18n::fmt(tl!("About {app}"), &[("app", "MGRC-PDF")]);
        let out = FormDialog::new(title, Bind::bound(&mut state)).shaped(|d| d.buttons([ok])).show(ui, |ui, _, _| {
            Stack::new().show(ui, |ui, _| {
                brand::logo(ui, PictureSize::Thumb(ThumbSize::Large));
                let _ = Text::new("MGRC-PDF".to_string()).role(TypeRole::Heading).show(ui);
                let version = crate::i18n::fmt(tl!("Version {version}"), &[("version", &pdfcraft_engine::build_info::version())]);
                let _ = Text::new(version).shade(Shade::Muted).show(ui);
                let _ = Text::new(tl!("PDF workbench for Malaysian Genomics Resource Centre Berhad.").to_string()).show(ui);
                let _ = Text::new(brand::CREDIT.to_string()).show(ui);
                for l in pdfcraft_engine::links::LINKS {
                    if clicked(&Button::new(tl!(l.label).to_string()).icon(IconId::new(l.icon)).show(ui)) {
                        *link = Some(l.url.to_string());
                    }
                }
            });
            true
        });
        out.closed.map(|_| DialogResult::Ok(()))
    }
}

impl PdfCraftApp {
    /// Opens the About window (Help ▸ About, `help.about`).
    pub(crate) fn open_about(&mut self) {
        crate::dialogs::host::open(self, AboutDialog::new());
    }

    /// Opens the link the user activated in the About window, the way the `help.*` link commands do.
    pub(crate) fn about_pass(&mut self, _ctx: &egui::Context) {
        let Some(url) = self.dialogs.get_mut::<AboutDialog>().and_then(AboutDialog::take_link) else {
            return;
        };
        self.open_url(&url);
    }
}
