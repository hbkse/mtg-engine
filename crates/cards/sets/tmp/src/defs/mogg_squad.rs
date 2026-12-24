use crate::helpers::*;
use crate::ids::MOGG_SQUAD;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Mogg Squad: This creature gets -1/-1 for each other creature on the battlefield.
pub fn card() -> CardDefinition {
    let fewer = || Amount::Scaled(Box::new(count(ObjectFilter::creature().other())), -1);
    CardDefinition::creature(MOGG_SQUAD, "Mogg Squad", "{1}{R}", &["Goblin"], 3, 3).with_ability(
        Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: fewer(),
            toughness: fewer(),
        }),
    )
}
