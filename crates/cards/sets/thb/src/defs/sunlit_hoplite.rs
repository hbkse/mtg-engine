use crate::helpers::*;
use crate::ids::SUNLIT_HOPLITE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::target::ObjectFilter;

// Sunlit Hoplite: During your turn, this creature has first strike.
// This creature gets +1/+0 as long as you control an Elspeth planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUNLIT_HOPLITE,
        "Sunlit Hoplite",
        "{1}{W}",
        &["Human", "Soldier"],
        2,
        1,
    )
    .with_ability(Ability::as_long_as(
        Condition::YourTurn,
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::FirstStrike)),
        },
    ))
    .with_ability(Ability::as_long_as(
        you_control_one(
            ObjectFilter::permanent()
                .with_type(CardType::Planeswalker)
                .subtype("Elspeth")
                .you_control(),
        ),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(0),
        },
    ))
}
