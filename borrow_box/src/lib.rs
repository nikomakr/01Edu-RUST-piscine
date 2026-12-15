#[derive(Debug, Clone, Eq, PartialEq)]
pub struct GameSession {
    pub id: u32,
    pub p1: (String, u32),
    pub p2: (String, u32),
    pub nb_games: u32,
}

impl GameSession {
    pub fn new(id: u32, p1_name: String, p2_name: String, nb_games: u32) -> GameSession {
        GameSession {
            id,
            p1: (p1_name, 0),
            p2: (p2_name, 0),
            nb_games,
        }
    }

    fn is_finished(&self) -> bool {
        self.p1.1 * 2 > self.nb_games || self.p2.1 * 2 > self.nb_games
    }

    pub fn read_winner(&self) -> Option<&(String, u32)> {
        match self.p1.1.cmp(&self.p2.1) {
            std::cmp::Ordering::Greater => Some(&self.p1),
            std::cmp::Ordering::Less => Some(&self.p2),
            std::cmp::Ordering::Equal => None,
        }
    }

    pub fn update_score(&mut self, user_name: &str) {
        if self.is_finished() {
            return;
        }
        if self.p1.0 == user_name {
            self.p1.1 += 1;
        } else if self.p2.0 == user_name {
            self.p2.1 += 1;
        }
    }

    pub fn delete(self) -> String {
        format!("game deleted: id -> {}", self.id)
    }
}
