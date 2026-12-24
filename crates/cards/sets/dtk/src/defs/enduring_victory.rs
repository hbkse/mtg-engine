use crate::ids::ENDURING_VICTORY;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Enduring Victory: Destroy target attacking or blocking creature. Bolster 1. (Choose a creature with the least toughness among creatures you control and put a +1/+1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(ENDURING_VICTORY, "Enduring Victory", "{4}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::bolster(Amount::Fixed(1)),
        ]),
    )
}
