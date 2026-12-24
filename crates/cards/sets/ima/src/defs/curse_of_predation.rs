use crate::helpers::*;
use crate::ids::CURSE_OF_PREDATION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Curse of Predation: Enchant player
// Whenever a creature attacks enchanted player, put a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::aura_enchanting_player(
        CURSE_OF_PREDATION,
        "Curse of Predation",
        "{2}{G}",
        ControllerFilter::Any,
    )
    .with_subtypes(&["Aura", "Curse"])
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::Attacked)
                    .object(ObjectFilter::creature())
                    .with(EventPredicate::ObjectAttackedPlayer(
                        PlayerRef::EnchantedPlayer,
                    )),
            ),
            vec![],
            plus_one(Objects::Triggering, 1),
        )
        .with_text("Whenever a creature attacks enchanted player, put a +1/+1 counter on it."),
    )
}
