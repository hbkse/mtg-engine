use crate::helpers::*;
use crate::ids::CHAMPION_OF_THE_FLAME;
use mtg_engine_core::ability::{Ability, Keyword::Trample, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Champion of the Flame: Trample
// This creature gets +2/+2 for each Aura and Equipment attached to it.
pub fn card() -> CardDefinition {
    let attached = || {
        Amount::Scaled(
            Box::new(count(
                ObjectFilter::permanent()
                    .subtype("Aura")
                    .subtype("Equipment")
                    .attached_to_this(),
            )),
            2,
        )
    };
    CardDefinition::creature(
        CHAMPION_OF_THE_FLAME,
        "Champion of the Flame",
        "{1}{R}",
        &["Human", "Warrior"],
        1,
        1,
    )
    .with_keywords(&[Trample])
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: attached(),
        toughness: attached(),
    }))
}
