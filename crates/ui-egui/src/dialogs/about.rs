//! Help ▸ About: the framework's hosted About dialog over the app's info and the baked credits.

use craft::behavior::IconId;
use craft::ui::patterns::form_dialogs::{AboutImage, AboutInfo, AboutLink, AboutTab, HostedAbout};

use crate::{PdfCraftApp, brand};

/// What the About tab shows: MGRC-PDF's name, blurb and version, the MGRC mark, the credit line and the links. No
/// "Part of" logo: the framework draws it at icon size, too small to read.
fn info() -> AboutInfo {
    let info =
        AboutInfo::new("MGRC-PDF", tl!("PDF workbench for Malaysian Genomics Resource Centre Berhad."), pdfcraft_engine::build_info::version())
            .mark(AboutImage::svg("MGRC", brand::MARK))
            .built_with(brand::CREDIT);
    info.links(pdfcraft_engine::links::LINKS.iter().map(|l| AboutLink::new(tl!(l.label).to_string(), l.url).icon(IconId::new(l.icon))))
}

impl PdfCraftApp {
    /// Opens the About window on `tab` (Help ▸ About, `help.about`).
    pub(crate) fn open_about(&mut self, tab: AboutTab) {
        crate::dialogs::host::open(self, HostedAbout::new(info(), crate::credits_data::credits()).tab(tab));
    }

    /// Opens the link the user activated in the About window, the way the `help.*` link commands do.
    pub(crate) fn about_pass(&mut self, _ctx: &egui::Context) {
        let Some(url) = self.dialogs.get_mut::<HostedAbout>().and_then(HostedAbout::take_link) else {
            return;
        };
        self.open_url(&url);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn about_shows_the_company_and_the_credit() {
        let info = super::info();
        let credit: craft::ui::runtime::env::Label = crate::brand::CREDIT.into();
        assert_eq!(info.built_with, credit);
        assert!(info.part_of.is_none(), "no unreadable \"Part of\" logo");
    }

    #[test]
    fn about_links_keep_their_icons_and_destinations() {
        let info = super::info();
        assert_eq!(info.links.len(), pdfcraft_engine::links::LINKS.len());
        for (shown, expected) in info.links.iter().zip(pdfcraft_engine::links::LINKS) {
            assert_eq!(shown.url, expected.url);
            assert_eq!(shown.icon, Some(craft::behavior::IconId::new(expected.icon)));
        }
    }
}
