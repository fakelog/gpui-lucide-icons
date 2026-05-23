use gpui::{App, IntoElement, RenderOnce, SharedString, Window};
use gpui_component::{Icon, IconNamed};
use gpui_component_macros::icon_named;

icon_named!(IconName, "assets/icons");

impl RenderOnce for IconName {
    fn render(self, _: &mut Window, _cx: &mut App) -> impl IntoElement {
        Icon::empty().path(self.path())
    }
}
