#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowList<T> {
    pub id: T,
    pub tabs: Vec<T>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GroupList<T> {
    pub id: T,
    pub window: Option<T>,
    pub members: Vec<T>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TabHome<T> {
    pub id: T,
    pub window: Option<T>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Layout<T> {
    pub windows: Vec<WindowList<T>>,
    pub groups: Vec<GroupList<T>>,
    pub tabs: Vec<TabHome<T>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Moved {
    Applied,
    MissingWindow,
    MissingGroup,
}

impl<T: Clone + PartialEq> Layout<T> {
    pub fn has_window(&self, id: &T) -> bool {
        self.windows.iter().any(|w| &w.id == id)
    }

    pub fn remove_tab(&mut self, tab: &T) {
        for window in &mut self.windows {
            window.tabs.retain(|t| t != tab);
        }
        for group in &mut self.groups {
            group.members.retain(|t| t != tab);
        }
        self.tabs.retain(|home| &home.id != tab);
    }

    pub fn move_tab(&mut self, tab: &T, dest: &T, index: usize) -> Moved {
        if !self.has_window(dest) {
            return Moved::MissingWindow;
        }
        for window in &mut self.windows {
            window.tabs.retain(|t| t != tab);
        }
        if let Some(window) = self.windows.iter_mut().find(|w| &w.id == dest) {
            let at = index.min(window.tabs.len());
            window.tabs.insert(at, tab.clone());
        }
        for group in &mut self.groups {
            if group.window.as_ref() != Some(dest) {
                group.members.retain(|t| t != tab);
            }
        }
        for home in &mut self.tabs {
            if &home.id == tab {
                home.window = Some(dest.clone());
            }
        }
        Moved::Applied
    }

    pub fn move_group(&mut self, group: &T, dest: &T) -> Moved {
        if !self.has_window(dest) {
            return Moved::MissingWindow;
        }
        let Some(members) = self
            .groups
            .iter()
            .find(|g| &g.id == group)
            .map(|g| g.members.clone())
        else {
            return Moved::MissingGroup;
        };
        for window in &mut self.windows {
            window.tabs.retain(|t| !members.contains(t));
        }
        if let Some(window) = self.windows.iter_mut().find(|w| &w.id == dest) {
            for member in &members {
                if !window.tabs.contains(member) {
                    window.tabs.push(member.clone());
                }
            }
        }
        for other in &mut self.groups {
            if &other.id == group {
                other.window = Some(dest.clone());
            } else {
                other.members.retain(|t| !members.contains(t));
            }
        }
        for home in &mut self.tabs {
            if members.contains(&home.id) {
                home.window = Some(dest.clone());
            }
        }
        Moved::Applied
    }
}
