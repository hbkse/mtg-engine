//! Melee (rule 702.121): "Whenever this creature attacks, it gets +1/+1
//! until end of turn for each opponent you attacked with a creature this
//! combat" (702.121a). The opponents are counted as the ability resolves,
//! by what this combat's attackers were declared attacking: a creature that
//! entered attacking doesn't count, nor does an attack on a planeswalker or
//! a battle, and it doesn't matter what became of the attackers. Each
//! instance triggers separately (702.121b).

use crate::ability::{Ability, Trigger, Who};
use crate::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use crate::event::{EventFilter, EventPredicate, Window};

impl Amount {
    /// "The number of opponents you attacked this combat" (rule 508.1b:
    /// with a creature declared as an attacker).
    pub fn opponents_attacked_this_combat() -> Amount {
        Amount::CountPlayers {
            players: PlayerRef::EachOpponent,
            condition: Box::new(Condition::Happened {
                event: EventFilter::attacked(Who::You)
                    .with(EventPredicate::ObjectAttackedPlayer(PlayerRef::ThatPlayer)),
                window: Window::ThisCombat,
            }),
        }
    }
}

impl Ability {
    /// Melee (rule 702.121a).
    pub fn melee() -> Ability {
        Self::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: Amount::opponents_attacked_this_combat(),
                toughness: Amount::opponents_attacked_this_combat(),
            },
        )
        .with_text("Melee (Whenever this creature attacks, it gets +1/+1 until end of turn for each opponent you attacked this combat.)")
    }
}
