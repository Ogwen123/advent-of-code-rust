pub fn lines(data: String) -> Vec<String> {
    let split = if data.contains("\r") { "\r\n" } else { "\n" };

    data.split(split)
        .map(|x| x.to_string())
        .collect::<Vec<String>>()
}

pub fn line(data: String) -> String {
    let split = if data.contains("\r") { "\r\n" } else { "\n" };

    data.replace(split, "")
}

pub struct Grid {
    content: Vec<char>,
    w: usize,
    h: usize,
}

impl Grid {
    pub fn from(data: String) -> Self {
        let split = if data.contains("\r") { "\r\n" } else { "\n" };

        let lines = data.split(split);

        let w = lines.clone().next().unwrap().len();

        let grid = lines
            .map(|x| x.chars().collect::<Vec<char>>())
            .flatten()
            .collect::<Vec<char>>();

        let h = grid.len() / w;

        Grid {
            content: grid,
            w,
            h,
        }
    }

    pub fn get(self, x: usize, y: usize) -> char {
        self.content[self.w * y + x]
    }

    pub fn get_square(&self, x: usize, y: usize, size: usize) -> Option<(char, char, char, char)> {
        if x + size > self.w || y + size > self.h {
            return None;
        }

        Some((
            self.content[self.w * y + x],
            self.content[self.w * y + x + size],
            self.content[self.w * (y + size) + x],
            self.content[self.w * (y + size) + x + size],
        ))
    }

    pub fn get_rotated_square(
        &self,
        x: usize,
        y: usize,
        size: usize,
        r: usize,
    ) -> Option<(char, char, char, char)> {
        Some((
            self.content[self.w * y + x + r],
            self.content[self.w * (y + r) + x + size],
            self.content[self.w * (y + size - r) + x],
            self.content[self.w * (y + size) + x + size - r],
        ))
    }

    pub fn w(&self) -> usize {
        self.w.clone()
    }

    pub fn h(&self) -> usize {
        self.h.clone()
    }
}
