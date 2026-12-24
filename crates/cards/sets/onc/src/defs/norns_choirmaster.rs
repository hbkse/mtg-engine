use crate::helpers::*;
use crate::ids::NORNS_CHOIRMASTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Norn's Choirmaster: Flying, first strike
// Whenever a commander you control enters or attacks, proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)
pub fn card() -> CardDefinition {
    let commander = || ObjectFilter::permanent().commander().you_control();
    CardDefinition::creature(NORNS_CHOIRMASTER, "Norn's Choirmaster", "{3}{W}{W}", &["Phyrexian", "Angel"], 5, 4)
.with_keywords(&[Keyword::Flying, Keyword::FirstStrike])
.with_ability(Ability::triggered(
    Trigger::AnyOf(vec![Trigger::enters(commander()), Trigger::attacks(commander())]),
    vec![],
    Effect::Proliferate,
).with_text("Whenever a commander you control enters or attacks, proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)"))
}
