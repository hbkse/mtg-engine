use crate::ids::ROAST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Roast: Roast deals 5 damage to target creature without flying.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ROAST, "Roast", "{1}{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().without_keyword(Keyword::Flying),
        )],
        Effect::damage(5, 0),
    )
}
