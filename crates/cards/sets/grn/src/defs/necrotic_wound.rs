use crate::helpers::*;
use crate::ids::NECROTIC_WOUND;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Necrotic Wound: Undergrowth — Target creature gets -X/-X until end of turn, where X is the number of creature cards in your graveyard. If that creature would die this turn, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(NECROTIC_WOUND, "Necrotic Wound", "{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            // X is determined as the spell resolves.
            Effect::Pump {
                what: Objects::Target(0),
                power: Amount::Scaled(Box::new(undergrowth()), -1),
                toughness: Amount::Scaled(Box::new(undergrowth()), -1),
            },
            exile_instead_of_dying(0),
        ]),
    )
}
