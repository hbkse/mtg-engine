use crate::helpers::*;
use crate::ids::ANGELIC_CHORUS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};

// Angelic Chorus: Whenever a creature you control enters, you gain life equal to its toughness.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ANGELIC_CHORUS, "Angelic Chorus", "{3}{W}{W}").with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control()),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::Toughness,
                },
            },
        )
        .with_text("Whenever a creature you control enters, you gain life equal to its toughness."),
    )
}
