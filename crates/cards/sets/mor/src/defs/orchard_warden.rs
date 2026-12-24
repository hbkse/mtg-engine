use crate::ids::ORCHARD_WARDEN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Orchard Warden: Whenever another Treefolk creature you control enters, you may gain life equal to that creature's toughness.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORCHARD_WARDEN,
        "Orchard Warden",
        "{4}{G}{G}",
        &["Treefolk", "Shaman"],
        4,
        6,
    )
    .with_ability(
        // Its toughness is read as this resolves, or as it last existed
        // (608.2h).
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::creature()
                    .you_control()
                    .other()
                    .subtype("Treefolk"),
            ),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Quantity {
                        of: Objects::Triggering,
                        what: Quantity::Toughness,
                    },
                }),
            },
        )
        .with_text("Whenever another Treefolk creature you control enters, you may gain life equal to that creature's toughness."),
    )
}
