//! Ingest (rule 702.115): a triggered ability, built from
//! `Trigger::this_deals_combat_damage_to_player` and an exile of the top
//! card of the damaged player's library; nothing in the engine knows about
//! it. Each instance triggers separately (702.115b).

use crate::ability::{Ability, Trigger};
use crate::effect::{Amount, Effect, Objects, PlayerRef};

impl Ability {
    /// Ingest (rule 702.115a): "Whenever this creature deals combat damage
    /// to a player, that player exiles the top card of their library." The
    /// damaged player rides after the event's object, as target 1.
    pub fn ingest() -> Ability {
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::exile(Objects::TopOfLibrary {
                of: PlayerRef::Triggering,
                count: Box::new(Amount::Fixed(1)),
            }),
        )
        .with_text("Ingest (Whenever this creature deals combat damage to a player, that player exiles the top card of their library.)")
    }
}
