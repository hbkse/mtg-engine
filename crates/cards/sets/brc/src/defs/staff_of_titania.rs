use crate::helpers::*;
use crate::ids::STAFF_OF_TITANIA;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Staff of Titania: Equipped creature gets +X/+X, where X is the number of Forests you control.
// Whenever equipped creature attacks, create a 1/1 green Forest Dryad land creature token. (It's affected by summoning sickness.)
// Equip {3}
pub fn card() -> CardDefinition {
    let forests = || count(ObjectFilter::permanent().subtype("Forest").you_control());
    CardDefinition::equipment(STAFF_OF_TITANIA, "Staff of Titania", "{2}", "{3}")
.with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
    filter: ObjectFilter::attached(),
    power: forests(),
    toughness: forests(),
}))
.with_ability(Ability::triggered(
    Trigger::attacks(ObjectFilter::attached()),
    vec![],
    Effect::create_tokens(token("brc", token_ids::FOREST_DRYAD), 1),
).with_text("Whenever equipped creature attacks, create a 1/1 green Forest Dryad land creature token. (It's affected by summoning sickness.)"))
}
