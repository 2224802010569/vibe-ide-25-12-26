use std::collections::{HashMap, HashSet};

use super::registry::Region;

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
            primary_sidebar_width: 240,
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
