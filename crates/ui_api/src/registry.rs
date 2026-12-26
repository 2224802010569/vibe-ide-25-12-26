use std::collections::HashSet;
use std::fmt;
use std::sync::Arc;

use gpui::{AnyView, App, Window};

/// The 7 IDE layout regions defined in `note/2_render.md`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Region {
    TitleBar,
    ActivityBar,
    PrimarySideBar,
    SecondarySideBar,
    EditorArea,
    Panel,
    StatusBar,
}

impl Region {
    pub fn title(self) -> &'static str {
        match self {
            Self::TitleBar => "TitleBar",
            Self::ActivityBar => "ActivityBar",
            Self::PrimarySideBar => "PrimarySideBar",
            Self::SecondarySideBar => "SecondarySideBar",
            Self::EditorArea => "EditorArea",
            Self::Panel => "Panel",
            Self::StatusBar => "StatusBar",
        }
    }
}

/// Section within a region slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Section {
    Header,
    Toolbar,
    Content,
    Footer,
}

/// Alignment within a section.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Align {
    Start,
    Center,
    End,
}

/// Target slot for an `ItemDescriptor` or `MenuDescriptor`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Slot {
    pub region: Region,
    pub section: Section,
    pub align: Align,
}

/// Visual representation of an item contribution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ItemKind {
    Button { action_id: String, label: String },
    Label { text: String },
}

/// A small UI item (button, label) placed into a `Slot`.
#[derive(Clone)]
pub struct ItemDescriptor {
    pub id: String,
    pub slot: Slot,
    pub order: i32,
    pub when: fn() -> bool,
    pub kind: ItemKind,
}

/// A container that hosts views inside a container-capable region.
#[derive(Clone)]
pub struct ViewContainer {
    pub id: String,
    pub title: String,
    pub location: Region,
    pub order: i32,
    pub when: fn() -> bool,
}

/// Result returned by `ViewDescriptor::build`.
pub struct BuiltView {
    pub view: AnyView,
    pub set_active: Box<dyn Fn(bool, &mut App)>,
}

/// Builder function producing a `BuiltView` once per view lifecycle.
pub type ViewBuilder = Arc<dyn Fn(&mut Window, &mut App) -> BuiltView + Send + Sync>;

/// A view hosted inside a `ViewContainer`.
#[derive(Clone)]
pub struct ViewDescriptor {
    pub id: String,
    pub container: String,
    pub title: String,
    pub order: i32,
    pub when: fn() -> bool,
    pub build: ViewBuilder,
}

/// A top-level dropdown menu button (e.g. `File ▾`) placed in a `Slot`.
#[derive(Clone)]
pub struct MenuDescriptor {
    pub id: String,
    pub slot: Slot,
    pub label: String,
    pub order: i32,
    pub when: fn() -> bool,
}

/// A single entry inside a `MenuDescriptor` dropdown.
#[derive(Clone)]
pub struct MenuEntryDescriptor {
    pub id: String,
    pub menu: String,
    pub label: String,
    pub order: i32,
    pub when: fn() -> bool,
    pub action_id: String,
}

/// Contribution registered by feature crates into `Registry`.
pub enum Contribution {
    Item(ItemDescriptor),
    Container(ViewContainer),
    View(ViewDescriptor),
    Menu(MenuDescriptor),
    MenuEntry(MenuEntryDescriptor),
}

/// Requests sent from feature crates to `render`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UiRequest {
    Reveal { view_id: String, by_user: bool },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegistryError {
    DuplicateId(String),
    InvalidSlot(String),
    UnknownContainer(String),
    UnknownMenu(String),
}

impl fmt::Display for RegistryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateId(id) => write!(f, "duplicate contribution id: {id}"),
            Self::InvalidSlot(msg) => write!(f, "invalid slot: {msg}"),
            Self::UnknownContainer(id) => write!(f, "unknown container: {id}"),
            Self::UnknownMenu(id) => write!(f, "unknown menu: {id}"),
        }
    }
}

impl std::error::Error for RegistryError {}

/// Central registry of UI contributions from all feature crates.
#[derive(Default)]
pub struct Registry {
    ids: HashSet<String>,
    items: Vec<ItemDescriptor>,
    containers: Vec<ViewContainer>,
    views: Vec<ViewDescriptor>,
    menus: Vec<MenuDescriptor>,
    menu_entries: Vec<MenuEntryDescriptor>,
}

impl Registry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, c: Contribution) -> Result<(), RegistryError> {
        match c {
            Contribution::Item(item) => self.add_item(item),
            Contribution::Container(container) => self.add_container(container),
            Contribution::View(view) => self.add_view(view),
            Contribution::Menu(menu) => self.add_menu(menu),
            Contribution::MenuEntry(entry) => self.add_menu_entry(entry),
        }
    }

    pub fn validate(&self) -> Result<(), RegistryError> {
        let container_ids: HashSet<&str> =
            self.containers.iter().map(|c| c.id.as_str()).collect();
        for view in &self.views {
            if !container_ids.contains(view.container.as_str()) {
                return Err(RegistryError::UnknownContainer(view.container.clone()));
            }
        }

        let menu_ids: HashSet<&str> = self.menus.iter().map(|m| m.id.as_str()).collect();
        for entry in &self.menu_entries {
            if !menu_ids.contains(entry.menu.as_str()) {
                return Err(RegistryError::UnknownMenu(entry.menu.clone()));
            }
        }
        Ok(())
    }

    pub fn items(&self, slot: Slot) -> Vec<&ItemDescriptor> {
        let mut matched: Vec<&ItemDescriptor> = self
            .items
            .iter()
            .filter(|i| i.slot == slot && (i.when)())
            .collect();
        matched.sort_by(|a, b| a.order.cmp(&b.order).then_with(|| a.id.cmp(&b.id)));
        matched
    }

    pub fn items_in_region(&self, region: Region) -> Vec<&ItemDescriptor> {
        let mut matched: Vec<&ItemDescriptor> = self
            .items
            .iter()
            .filter(|i| i.slot.region == region && (i.when)())
            .collect();
        matched.sort_by(|a, b| a.order.cmp(&b.order).then_with(|| a.id.cmp(&b.id)));
        matched
    }

    pub fn containers(&self, region: Region) -> Vec<&ViewContainer> {
        let mut matched: Vec<&ViewContainer> = self
            .containers
            .iter()
            .filter(|c| c.location == region && (c.when)())
            .collect();
        matched.sort_by(|a, b| a.order.cmp(&b.order).then_with(|| a.id.cmp(&b.id)));
        matched
    }

    pub fn views(&self, container_id: &str) -> Vec<&ViewDescriptor> {
        let mut matched: Vec<&ViewDescriptor> = self
            .views
            .iter()
            .filter(|v| v.container == container_id && (v.when)())
            .collect();
        matched.sort_by(|a, b| a.order.cmp(&b.order).then_with(|| a.id.cmp(&b.id)));
        matched
    }

    pub fn menus_in_region(&self, region: Region) -> Vec<&MenuDescriptor> {
        let mut matched: Vec<&MenuDescriptor> = self
            .menus
            .iter()
            .filter(|m| m.slot.region == region && (m.when)())
            .collect();
        matched.sort_by(|a, b| a.order.cmp(&b.order).then_with(|| a.id.cmp(&b.id)));
        matched
    }

    pub fn menu_entries(&self, menu_id: &str) -> Vec<&MenuEntryDescriptor> {
        let mut matched: Vec<&MenuEntryDescriptor> = self
            .menu_entries
            .iter()
            .filter(|e| e.menu == menu_id && (e.when)())
            .collect();
        matched.sort_by(|a, b| a.order.cmp(&b.order).then_with(|| a.id.cmp(&b.id)));
        matched
    }

    fn claim_id(&mut self, id: &str) -> Result<(), RegistryError> {
        if !self.ids.insert(id.to_string()) {
            return Err(RegistryError::DuplicateId(id.to_string()));
        }
        Ok(())
    }

    fn add_item(&mut self, item: ItemDescriptor) -> Result<(), RegistryError> {
        if !is_valid_item_slot(item.slot) {
            return Err(RegistryError::InvalidSlot(format!(
                "item '{}' cannot target {:?}",
                item.id, item.slot.region
            )));
        }
        self.claim_id(&item.id)?;
        self.items.push(item);
        Ok(())
    }

    fn add_container(&mut self, container: ViewContainer) -> Result<(), RegistryError> {
        if !is_container_region(container.location) {
            return Err(RegistryError::InvalidSlot(format!(
                "container '{}' cannot be placed in {:?}",
                container.id, container.location
            )));
        }
        self.claim_id(&container.id)?;
        self.containers.push(container);
        Ok(())
    }

    fn add_view(&mut self, view: ViewDescriptor) -> Result<(), RegistryError> {
        self.claim_id(&view.id)?;
        self.views.push(view);
        Ok(())
    }

    fn add_menu(&mut self, menu: MenuDescriptor) -> Result<(), RegistryError> {
        if !is_valid_item_slot(menu.slot) {
            return Err(RegistryError::InvalidSlot(format!(
                "menu '{}' cannot target {:?}",
                menu.id, menu.slot.region
            )));
        }
        self.claim_id(&menu.id)?;
        self.menus.push(menu);
        Ok(())
    }

    fn add_menu_entry(&mut self, entry: MenuEntryDescriptor) -> Result<(), RegistryError> {
        self.claim_id(&entry.id)?;
        self.menu_entries.push(entry);
        Ok(())
    }
}

fn is_valid_item_slot(slot: Slot) -> bool {
    !matches!(
        (slot.region, slot.section),
        (Region::EditorArea, Section::Content)
    )
}

fn is_container_region(region: Region) -> bool {
    matches!(
        region,
        Region::ActivityBar | Region::PrimarySideBar | Region::SecondarySideBar | Region::Panel
    )
}

#[cfg(test)]
mod tests {
    use gpui::{AppContext as _, Empty, IntoElement};

    use super::*;

    fn always() -> bool {
        true
    }

    fn noop_builder() -> ViewBuilder {
        Arc::new(|_window, cx| {
            let view = cx.new(|_| EmptyView);
            BuiltView {
                view: view.into(),
                set_active: Box::new(|_, _| {}),
            }
        })
    }

    struct EmptyView;
    impl gpui::Render for EmptyView {
        fn render(
            &mut self,
            _window: &mut Window,
            _cx: &mut gpui::Context<Self>,
        ) -> impl IntoElement {
            Empty
        }
    }

    #[test]
    fn duplicate_view_id_keeps_first() {
        let mut reg = Registry::new();
        reg.add(Contribution::Container(ViewContainer {
            id: "c".to_string(),
            title: "C".to_string(),
            location: Region::PrimarySideBar,
            order: 10,
            when: always,
        }))
        .unwrap();
        reg.add(Contribution::View(ViewDescriptor {
            id: "v.dup".to_string(),
            container: "c".to_string(),
            title: "First".to_string(),
            order: 10,
            when: always,
            build: noop_builder(),
        }))
        .unwrap();

        let err = reg.add(Contribution::View(ViewDescriptor {
            id: "v.dup".to_string(),
            container: "c".to_string(),
            title: "Second".to_string(),
            order: 20,
            when: always,
            build: noop_builder(),
        }));
        assert_eq!(err.err(), Some(RegistryError::DuplicateId("v.dup".to_string())));
        let views = reg.views("c");
        assert_eq!(views.len(), 1);
        assert_eq!(views[0].title, "First");
    }

    #[test]
    fn validate_rejects_unknown_container_and_unknown_menu() {
        let mut reg = Registry::new();
        reg.add(Contribution::View(ViewDescriptor {
            id: "coding.view".to_string(),
            container: "missing.container".to_string(),
            title: "Missing".to_string(),
            order: 10,
            when: always,
            build: noop_builder(),
        }))
        .unwrap();
        assert_eq!(
            reg.validate(),
            Err(RegistryError::UnknownContainer("missing.container".to_string()))
        );

        let mut reg2 = Registry::new();
        reg2.add(Contribution::MenuEntry(MenuEntryDescriptor {
            id: "x.export".to_string(),
            menu: "missing.menu".to_string(),
            label: "Export".to_string(),
            order: 10,
            when: always,
            action_id: "x.export".to_string(),
        }))
        .unwrap();
        assert_eq!(
            reg2.validate(),
            Err(RegistryError::UnknownMenu("missing.menu".to_string()))
        );
    }
}
