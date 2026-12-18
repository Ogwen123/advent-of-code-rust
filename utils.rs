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

pub struct Grid<T> {
    pub content: Vec<T>,
    pub w: usize,
    pub h: usize,
}

impl<T> Grid<T>
where
    T: From<char> + ToString + Copy,
{
    pub fn from(data: String) -> Self {
        let split = if data.contains("\r") { "\r\n" } else { "\n" };

        let lines = data.split(split);

        let w = lines.clone().next().unwrap().len();

        let grid = lines
            .map(|x| x.chars().map(|x| x.into()).collect::<Vec<T>>())
            .flatten()
            .collect::<Vec<T>>();

        let h = grid.len() / w;

        Grid {
            content: grid,
            w,
            h,
        }
    }

    pub fn get(&self, x: usize, y: usize) -> T {
        self.content[self.w * y + x]
    }

    pub fn set(&mut self, x: usize, y: usize, value: T) {
        self.content[self.w * y + x] = value;
    }

    pub fn w(&self) -> usize {
        self.w.clone()
    }

    pub fn h(&self) -> usize {
        self.h.clone()
    }

    pub fn print(&self) {
        println!(
            "{}",
            self.content
                .chunks(self.w)
                .map(|chunk| chunk.iter().map(|x| x.to_string()).collect::<String>())
                .collect::<Vec<String>>()
                .join("\n")
        );
    }
}
