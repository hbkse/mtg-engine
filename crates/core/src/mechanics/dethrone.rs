//! Dethrone (rule 702.105): "Whenever this creature attacks the player with
//! the most life or tied for most life, put a +1/+1 counter on this
//! creature" (702.105a). Who has the most life is part of the event, looked
//! at as attackers are declared and never again; attacking a planeswalker or
//! a battle isn't attacking a player. Each instance triggers separately
//! (702.105b).

use crate::ability::{Ability, Trigger};
use crate::effect::{Amount, Effect, Objects};
use crate::object::CounterKind;
use crate::target::{ControllerFilter, ObjectFilter};

impl Ability {
    /// Dethrone (rule 702.105a).
    pub fn dethrone() -> Ability {
        Self::triggered(
            Trigger::attacks(
                ObjectFilter::attached_self().attacking_player(ControllerFilter::MostLife),
            ),
            vec![],
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            },
        )
        .with_text("Dethrone (Whenever this creature attacks the player with the most life or tied for most life, put a +1/+1 counter on it.)")
    }
}
