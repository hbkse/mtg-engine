use crate::ids::NEUTRALIZE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Neutralize: Counter target spell.
// Cycling {2}
pub fn card() -> CardDefinition {
    CardDefinition::instant(NEUTRALIZE, "Neutralize", "{1}{U}{U}")
        .with_ability(Ability::cycling("{2}"))
        .spell(
            vec![TargetSpec::object(ObjectFilter::spell())],
            Effect::counter(0),
        )
}
