use crate::ids::BLOODLINE_CULLING;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Bloodline Culling: Choose one —
// • Target creature gets -5/-5 until end of turn.
// • Creature tokens get -2/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BLOODLINE_CULLING, "Bloodline Culling", "{1}{B}{B}").modal(vec![
        (vec![TargetSpec::creature()], Effect::pump(0, -5, -5)),
        (
            vec![],
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::creature().token(true)),
                power: Amount::Fixed(-2),
                toughness: Amount::Fixed(-2),
            },
        ),
    ])
}
