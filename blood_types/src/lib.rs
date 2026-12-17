use std::{fmt, str::FromStr};

#[derive(PartialEq, Eq, Hash, Clone, Copy)]
pub enum Antigen {
    A,
    AB,
    B,
    O,
}

#[derive(PartialEq, Eq, Hash, Clone, Copy)]
pub enum RhFactor {
    Positive,
    Negative,
}

#[derive(PartialEq, Eq, Hash, Clone, Copy)]
pub struct BloodType {
    pub antigen: Antigen,
    pub rh_factor: RhFactor,
}

const ALL: [BloodType; 8] = [
    BloodType { antigen: Antigen::AB, rh_factor: RhFactor::Positive },
    BloodType { antigen: Antigen::AB, rh_factor: RhFactor::Negative },
    BloodType { antigen: Antigen::O, rh_factor: RhFactor::Positive },
    BloodType { antigen: Antigen::O, rh_factor: RhFactor::Negative },
    BloodType { antigen: Antigen::A, rh_factor: RhFactor::Positive },
    BloodType { antigen: Antigen::A, rh_factor: RhFactor::Negative },
    BloodType { antigen: Antigen::B, rh_factor: RhFactor::Positive },
    BloodType { antigen: Antigen::B, rh_factor: RhFactor::Negative },
];

impl FromStr for BloodType {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let rh_factor = match s.chars().last() {
            Some('+') => RhFactor::Positive,
            Some('-') => RhFactor::Negative,
            _ => return Err(()),
        };
        let antigen = match &s[..s.len() - 1] {
            "A" => Antigen::A,
            "AB" => Antigen::AB,
            "B" => Antigen::B,
            "O" => Antigen::O,
            _ => return Err(()),
        };
        Ok(BloodType { antigen, rh_factor })
    }
}

impl fmt::Debug for BloodType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let antigen = match self.antigen {
            Antigen::A => "A",
            Antigen::AB => "AB",
            Antigen::B => "B",
            Antigen::O => "O",
        };
        let rh = match self.rh_factor {
            RhFactor::Positive => "+",
            RhFactor::Negative => "-",
        };
        write!(f, "{}{}", antigen, rh)
    }
}

impl BloodType {
    pub fn can_receive_from(self, other: Self) -> bool {
        let antigen_ok = match self.antigen {
            Antigen::AB => true,
            Antigen::A => matches!(other.antigen, Antigen::A | Antigen::O),
            Antigen::B => matches!(other.antigen, Antigen::B | Antigen::O),
            Antigen::O => other.antigen == Antigen::O,
        };
        let rh_ok = self.rh_factor == RhFactor::Positive
            || other.rh_factor == RhFactor::Negative;
        antigen_ok && rh_ok
    }

    pub fn donors(self) -> Vec<Self> {
        ALL.iter()
            .copied()
            .filter(|donor| self.can_receive_from(*donor))
            .collect()
    }

    pub fn recipients(self) -> Vec<Self> {
        ALL.iter()
            .copied()
            .filter(|recipient| recipient.can_receive_from(self))
            .collect()
    }
}
