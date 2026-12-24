use crate::ids::CURSE_OF_THE_FORSAKEN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, That};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Curse of the Forsaken: Enchant player
// Whenever a creature attacks enchanted player, its controller gains 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::aura_enchanting_player(
        CURSE_OF_THE_FORSAKEN,
        "Curse of the Forsaken",
        "{2}{W}",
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
            Effect::GainLife {
                player: PlayerRef::ControllerOf(That::Triggering),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("Whenever a creature attacks enchanted player, its controller gains 1 life."),
    )
}
