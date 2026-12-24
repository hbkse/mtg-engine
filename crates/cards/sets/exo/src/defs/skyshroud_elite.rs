use crate::helpers::*;
use crate::ids::SKYSHROUD_ELITE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Skyshroud Elite: This creature gets +1/+2 as long as an opponent controls a nonbasic land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SKYSHROUD_ELITE, "Skyshroud Elite", "{G}", &["Elf"], 1, 1)
        .with_ability(Ability::as_long_as(
            one_exists(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .not_supertype(Supertype::Basic)
                    .opponent_controls(),
            ),
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached_self(),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(2),
            },
        ))
}
