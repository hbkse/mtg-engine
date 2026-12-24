use crate::ids::GREAT_DEFENDER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Great Defender: Target creature gets +0/+X until end of turn, where X is its mana value.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GREAT_DEFENDER, "Great Defender", "{W}").spell(
        vec![TargetSpec::creature()],
        Effect::Pump {
            what: Objects::Target(0),
            power: Amount::Fixed(0),
            toughness: Amount::Quantity {
                of: Objects::Target(0),
                what: Quantity::ManaValue,
            },
        },
    )
}
