use crate::ids::PIXIE_GUIDE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;

// Pixie Guide: Flying
// Grant an Advantage — If you would roll one or more dice, instead roll that many dice plus one and ignore the lowest roll.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PIXIE_GUIDE, "Pixie Guide", "{1}{U}", &["Faerie"], 1, 3)
        .with_keywords(&[Keyword::Flying])
        // Rules 614.1a / 706.6.
        .with_ability(Ability::Static(StaticAbility::RollExtraDie {
            who: Who::You,
            ignoring: Default::default(),
            next_time: false,
        }))
}
