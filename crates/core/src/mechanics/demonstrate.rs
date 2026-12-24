//! Demonstrate (rule 702.144): a triggered ability of a spell, built from
//! "when you cast this spell" (it functions on the stack, 113.6k) and two
//! copies of the spell, its controller's and the chosen opponent's (each
//! controls their own copy and may choose its targets, 707.10c). The spell
//! is copied even if it has left the stack by then, as it last existed
//! there (608.2h). Nothing in the engine knows about it. The only opponent
//! of a two-player game is the one chosen.

use crate::ability::{Ability, Trigger};
use crate::effect::{Effect, Objects, PlayerRef};

impl Ability {
    /// Demonstrate (rule 702.144a): "When you cast this spell, you may copy
    /// it and you may choose new targets for the copy. If you copy the
    /// spell, choose an opponent. That player copies the spell and may
    /// choose new targets for that copy."
    pub fn demonstrate() -> Ability {
        Self::triggered(
            Trigger::you_cast_this_spell(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::copy_spell(Objects::Triggering),
                    Effect::CopySpellBy {
                        spell: Objects::Triggering,
                        copier: PlayerRef::EachOpponent,
                    },
                ])),
            },
        )
        .with_text("Demonstrate (When you cast this spell, you may copy it. If you do, choose an opponent to also copy it. Players may choose new targets for their copies.)")
    }
}
