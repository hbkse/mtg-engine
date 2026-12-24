use crate::helpers::*;
use crate::ids::GHOULS_FEAST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Ghoul's Feast: Target creature gets +X/+0 until end of turn, where X is the number of creature cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GHOULS_FEAST, "Ghoul's Feast", "{1}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::Pump {
            what: Objects::Target(0),
            power: count(creature_card_in_your_graveyard()),
            toughness: Amount::Fixed(0),
        },
    )
}
