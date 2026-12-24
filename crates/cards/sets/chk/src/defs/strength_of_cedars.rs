use crate::helpers::*;
use crate::ids::STRENGTH_OF_CEDARS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Strength of Cedars: Target creature gets +X/+X until end of turn, where X is the number of lands you control.
pub fn card() -> CardDefinition {
    let lands = || {
        count(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        )
    };
    CardDefinition::instant(STRENGTH_OF_CEDARS, "Strength of Cedars", "{4}{G}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![TargetSpec::creature()],
            Effect::Pump {
                what: Objects::Target(0),
                power: lands(),
                toughness: lands(),
            },
        )
}
