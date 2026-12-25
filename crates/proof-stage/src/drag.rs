//! A drag over the picture. It belongs to the pointer that began it; every other finger or mouse changes nothing.

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Drag(Option<(i32, [i32; 2])>);

impl Drag {
    /// The pointer with this id goes down.
    pub fn begin(&mut self, pointer: i32, at: [i32; 2]) {
        if self.0.is_none_or(|(id, _)| id == pointer) {
            self.0 = Some((pointer, at));
        }
    }

    /// A pointer moves, with its main button or its finger down or not. Gives the way since the last call.
    pub fn go(&mut self, pointer: i32, at: [i32; 2], down: bool) -> Option<[f32; 2]> {
        let (_, from) = self.0.filter(|(id, _)| *id == pointer)?;
        self.0 = down.then_some((pointer, at));
        down.then_some([0, 1].map(|i| (at[i] - from[i]) as f32))
    }

    pub fn end(&mut self, pointer: i32) {
        self.0 = self.0.filter(|(id, _)| *id != pointer);
    }
}
