//! Annihilator (rule 702.86): a triggered ability, built from
//! `Trigger::this_attacks` and the defending player's sacrifice of N
//! permanents of their choice (`Effect::PlayerSacrifices`, rule 701.21a);
//! nothing in the engine knows about it. Each instance is its own
//! triggered ability, so several instances trigger separately (702.86b).

use crate::ability::{Ability, Trigger};
use crate::effect::{Amount, Effect, PlayerRef};
use crate::target::ObjectFilter;

impl Ability {
    /// Annihilator N (rule 702.86a): "Whenever this creature attacks,
    /// defending player sacrifices N permanents of their choice."
    pub fn annihilator(n: u32) -> Ability {
        let permanents = match n {
            1 => "a permanent".to_string(),
            n => format!("{} permanents", super::number_word(n as i32)),
        };
        Self::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::DefendingPlayer,
                filter: ObjectFilter::permanent(),
                count: Amount::Fixed(n as i32),
            },
        )
        .with_text(&format!(
            "Annihilator {n} (Whenever this creature attacks, defending player sacrifices {permanents} of their choice.)"
        ))
    }
}
