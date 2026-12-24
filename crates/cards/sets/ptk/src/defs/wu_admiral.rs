use crate::helpers::*;
use crate::ids::WU_ADMIRAL;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Wu Admiral: This creature gets +1/+1 as long as an opponent controls an Island.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WU_ADMIRAL,
        "Wu Admiral",
        "{4}{U}",
        &["Human", "Soldier"],
        3,
        3,
    )
    .with_ability(Ability::as_long_as(
        one_exists(
            ObjectFilter::permanent()
                .subtype("Island")
                .opponent_controls(),
        ),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        },
    ))
}
