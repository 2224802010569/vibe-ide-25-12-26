use std::collections::{HashMap, HashSet};

use crate::registry::{Region, Registry};

/// Persistent sizes for resizable regions in pixels.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegionSizes {
    pub title_bar_height: i32,
    pub activity_bar_width: i32,
    pub primary_sidebar_width: i32,
    pub secondary_sidebar_width: i32,
    pub panel_height: i32,
    pub status_bar_height: i32,
}

impl Default for RegionSizes {
    fn default() -> Self {
        Self {
            title_bar_height: 30,
            activity_bar_width: 48,
            primary_sidebar_width: 220,
            secondary_sidebar_width: 220,
            panel_height: 160,
            status_bar_height: 24,
        }
    }
}

/// Serializable layout state for the 7-region IDE workspace.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LayoutState {
    pub region_sizes: RegionSizes,
    pub hidden_regions: HashSet<Region>,
    pub active_containers: HashMap<Region, String>,
    pub collapsed_views: HashSet<String>,
    pub view_locations: HashMap<String, String>,
}

/// Pixel rectangle for a layout region.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub fn is_visible(self) -> bool {
        self.w > 0 && self.h > 0
    }
}

/// Computed rectangles for all 7 IDE regions from `note/2_render.md`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RegionRects {
    pub title_bar: Rect,
    pub activity_bar: Rect,
    pub primary_sidebar: Rect,
    pub secondary_sidebar: Rect,
    pub editor_area: Rect,
    pub panel: Rect,
    pub status_bar: Rect,
}

/// Returns true when a region has content and is not hidden.
/// `EditorArea` is always visible even when empty, per `note/2_render.md`.
pub fn is_region_visible(region: Region, registry: &Registry, layout: &LayoutState) -> bool {
    if region == Region::EditorArea {
        return true;
    }
    if layout.hidden_regions.contains(&region) {
        return false;
    }
    !registry.items_in_region(region).is_empty() || !registry.containers(region).is_empty()
}

/// Computes the 7-region layout rectangles for the given window client size.
pub fn compute_rects(
    width: i32,
    height: i32,
    registry: &Registry,
    layout: &LayoutState,
) -> RegionRects {
    let w = width.max(0);
    let h = height.max(0);
    let sizes = &layout.region_sizes;

    let title_h = visible_dim(Region::TitleBar, sizes.title_bar_height, registry, layout).min(h);
    let status_h =
        visible_dim(Region::StatusBar, sizes.status_bar_height, registry, layout).min(h - title_h);
    let mid_y = title_h;
    let mid_h = (h - title_h - status_h).max(0);

    let act_w = visible_dim(Region::ActivityBar, sizes.activity_bar_width, registry, layout).min(w);
    let left_w =
        visible_dim(Region::PrimarySideBar, sizes.primary_sidebar_width, registry, layout)
            .min(w - act_w);
    let right_w = visible_dim(
        Region::SecondarySideBar,
        sizes.secondary_sidebar_width,
        registry,
        layout,
    )
    .min(w - act_w - left_w);

    let center_x = act_w + left_w;
    let center_w = (w - center_x - right_w).max(0);
    let panel_h = visible_dim(Region::Panel, sizes.panel_height, registry, layout).min(mid_h);
    let editor_h = (mid_h - panel_h).max(0);

    RegionRects {
        title_bar: rect_if(0, 0, w, title_h),
        activity_bar: rect_if(0, mid_y, act_w, mid_h),
        primary_sidebar: rect_if(act_w, mid_y, left_w, mid_h),
        editor_area: Rect {
            x: center_x,
            y: mid_y,
            w: center_w,
            h: editor_h,
        },
        panel: rect_if(center_x, mid_y + editor_h, center_w, panel_h),
        secondary_sidebar: rect_if(center_x + center_w, mid_y, right_w, mid_h),
        status_bar: rect_if(0, h - status_h, w, status_h),
    }
}

fn visible_dim(region: Region, size: i32, registry: &Registry, layout: &LayoutState) -> i32 {
    if is_region_visible(region, registry, layout) {
        size.max(0)
    } else {
        0
    }
}

fn rect_if(x: i32, y: i32, w: i32, h: i32) -> Rect {
    if w > 0 && h > 0 {
        Rect { x, y, w, h }
    } else {
        Rect::default()
    }
}

#[cfg(test)]
mod tests {
    use crate::registry::{Align, Contribution, ItemDescriptor, ItemKind, Section, Slot};

    use super::*;

    fn always() -> bool {
        true
    }

    #[test]
    fn empty_regions_are_hidden_except_editor_area() {
        let reg = Registry::new();
        let layout = LayoutState::default();
        let rects = compute_rects(900, 600, &reg, &layout);

        assert!(!rects.title_bar.is_visible());
        assert!(!rects.activity_bar.is_visible());
        assert!(!rects.primary_sidebar.is_visible());
        assert!(!rects.secondary_sidebar.is_visible());
        assert!(!rects.panel.is_visible());
        assert!(!rects.status_bar.is_visible());
        assert_eq!(rects.editor_area, Rect { x: 0, y: 0, w: 900, h: 600 });
    }

    #[test]
    fn primary_sidebar_becomes_visible_when_it_has_item() {
        let mut reg = Registry::new();
        reg.add(Contribution::Item(ItemDescriptor {
            id: "coding.btn".to_string(),
            slot: Slot {
                region: Region::PrimarySideBar,
                section: Section::Header,
                align: Align::Start,
            },
            order: 10,
            when: always,
            kind: ItemKind::Button {
                action_id: "btn".to_string(),
                label: "Btn".to_string(),
            },
        }))
        .unwrap();

        let layout = LayoutState::default();
        let rects = compute_rects(900, 600, &reg, &layout);
        assert_eq!(rects.primary_sidebar, Rect { x: 0, y: 0, w: 220, h: 600 });
        assert_eq!(rects.editor_area, Rect { x: 220, y: 0, w: 680, h: 600 });
    }
}
