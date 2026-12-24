use crate::helpers::*;
use crate::ids::NIGHT_REVELERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Night Revelers: This creature has haste as long as an opponent controls a Human.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIGHT_REVELERS,
        "Night Revelers",
        "{4}{R}",
        &["Vampire"],
        4,
        4,
    )
    .with_ability(Ability::as_long_as(
        one_exists(
            ObjectFilter::permanent()
                .subtype("Human")
                .opponent_controls(),
        ),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Haste)),
        },
    ))
}
