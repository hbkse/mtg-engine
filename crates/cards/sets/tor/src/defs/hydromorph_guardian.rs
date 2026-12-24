use crate::helpers::*;
use crate::ids::HYDROMORPH_GUARDIAN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hydromorph Guardian: {U}, Sacrifice this creature: Counter target spell that targets a creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HYDROMORPH_GUARDIAN, "Hydromorph Guardian", "{2}{U}", &["Elemental"], 2, 2)
    .with_ability(Ability::activated(vec![mana("{U}"), Cost::SacrificeThis], vec![TargetSpec::object(ObjectFilter::spell().targeting(creatures_you_control()))], Effect::counter(0)).with_text("{U}, Sacrifice this creature: Counter target spell that targets a creature you control."))
}
