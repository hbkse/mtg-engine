use crate::helpers::*;
use crate::ids::INNER_CALM_OUTER_STRENGTH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Inner Calm, Outer Strength: Target creature gets +X/+X until end of turn, where X is the number of cards in your hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        INNER_CALM_OUTER_STRENGTH,
        "Inner Calm, Outer Strength",
        "{2}{G}",
    )
    .with_subtypes(&["Arcane"])
    .spell(
        vec![TargetSpec::creature()],
        Effect::Pump {
            what: Objects::Target(0),
            power: cards_in_your_hand(),
            toughness: cards_in_your_hand(),
        },
    )
}
