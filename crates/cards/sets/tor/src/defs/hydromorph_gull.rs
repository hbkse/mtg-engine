use crate::helpers::*;
use crate::ids::HYDROMORPH_GULL;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hydromorph Gull: Flying
// {U}, Sacrifice this creature: Counter target spell that targets a creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HYDROMORPH_GULL, "Hydromorph Gull", "{3}{U}{U}", &["Elemental", "Bird"], 3, 3)
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::activated(vec![mana("{U}"), Cost::SacrificeThis], vec![TargetSpec::object(ObjectFilter::spell().targeting(creatures_you_control()))], Effect::counter(0)).with_text("{U}, Sacrifice this creature: Counter target spell that targets a creature you control."))
}
