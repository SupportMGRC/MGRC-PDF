//! The MGRC mark and logo, drawn from the SVGs in `docs/brand/` exactly as shipped (AGENTS.md §1: the
//! logos are used unmodified), and the credit line. The pictures come from the framework's SVG source, which
//! bounds the decode and draws nothing for bytes it cannot read.

use craft::theme::Mode;
use craft::ui::contract::Show as _;
use craft::ui::display::{Picture, PictureSize};
use craft::ui::runtime::env::Env;

/// The MGRC mark (orange tile; reads on light and dark).
pub(crate) const MARK: &[u8] = include_bytes!("../../../docs/brand/mgrc-mark.svg");
/// The MGRC logo (mark + "Malaysian Genomics Resource Centre") for a light theme.
pub(crate) const LOGO: &[u8] = include_bytes!("../../../docs/brand/mgrc-logo.svg");
/// The MGRC logo with white lettering, for a dark theme.
pub(crate) const LOGO_WHITE: &[u8] = include_bytes!("../../../docs/brand/mgrc-logo-white.svg");

/// The company's name, as the logo's accessible label.
pub const COMPANY: &str = "Malaysian Genomics Resource Centre";

/// Credit line shown at the bottom of the home screen and in the About dialog.
pub const CREDIT: &str = "Developed and maintained by Noor";

/// The MGRC company logo at `size` (its height; the width follows the logo), in the variant that reads on the
/// current theme.
pub(crate) fn logo(ui: &mut egui::Ui, size: PictureSize) {
    let dark = Env::of(ui).view().mode() == Mode::Dark;
    let _ = Picture::svg(COMPANY.to_string(), if dark { LOGO_WHITE } else { LOGO }).extent(size).show(ui);
}
