use ratatui::layout::{Constraint, Direction, Layout, Rect};

pub struct LayoutBuilder {
    height: u16,
    width: u16,
}

impl LayoutBuilder {
    pub fn new(width: u16, height: u16) -> Self {
        Self { height, width }
    }

    pub fn split_vertical(&self, ratios: &[u16]) -> Vec<Rect> {
        let total: u16 = ratios.iter().sum();
        let constraints: Vec<Constraint> = ratios
            .iter()
            .map(|&r| Constraint::Percentage(((r as f32 / total as f32) * 100.0) as u16))
            .collect();

        Layout::default()
            .direction(Direction::Vertical)
            .constraints(constraints)
            .split(Rect {
                x: 0,
                y: 0,
                width: self.width,
                height: self.height,
            })
            .to_vec()
    }

    pub fn split_horizontal(&self, ratios: &[u16]) -> Vec<Rect> {
        let total: u16 = ratios.iter().sum();
        let constraints: Vec<Constraint> = ratios
            .iter()
            .map(|&r| Constraint::Percentage(((r as f32 / total as f32) * 100.0) as u16))
            .collect();

        Layout::default()
            .direction(Direction::Horizontal)
            .constraints(constraints)
            .split(Rect {
                x: 0,
                y: 0,
                width: self.width,
                height: self.height,
            })
            .to_vec()
    }
}
