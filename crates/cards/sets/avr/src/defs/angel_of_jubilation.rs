use crate::helpers::*;
use crate::ids::ANGEL_OF_JUBILATION;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Angel of Jubilation: Flying
// Other nonblack creatures you control get +1/+1.
// Players can't pay life or sacrifice creatures to cast spells or activate abilities.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANGEL_OF_JUBILATION,
        "Angel of Jubilation",
        "{1}{W}{W}{W}",
        &["Angel"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::anthem(
        creatures_you_control().other().not_color(Color::Black),
        1,
        1,
    ))
    // Rules 101.2 / 118.3 / 119.4b: mana abilities' costs too.
    .with_ability(Ability::Static(StaticAbility::players_cant_pay_for_costs(
        true,
        Some(ObjectFilter::creature()),
        true,
    )))
}
