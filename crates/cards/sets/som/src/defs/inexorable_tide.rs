use crate::ids::INEXORABLE_TIDE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Inexorable Tide: Whenever you cast a spell, proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(INEXORABLE_TIDE, "Inexorable Tide", "{3}{U}{U}").with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell()),
            vec![],
            Effect::Proliferate,
        )
        .with_text("Whenever you cast a spell, proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)"),
    )
}
