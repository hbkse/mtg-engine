use crate::helpers::*;
use crate::ids::AVATAR_OF_WOE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Avatar of Woe: If there are ten or more creature cards total in all graveyards, this spell costs {6} less to cast.
// Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
// {T}: Destroy target creature. It can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVATAR_OF_WOE,
        "Avatar of Woe",
        "{6}{B}{B}",
        &["Avatar"],
        6,
        5,
    )
    .with_ability(Ability::CostsLess {
        amount: 6,
        per: None,
        condition: Some(Condition::AmountAtLeast {
            amount: count(ObjectFilter::card_in_graveyard().with_type(CardType::Creature)),
            n: 10,
        }),
    })
    .with_keywords(&[Keyword::Fear])
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::destroy_no_regeneration(Objects::Target(0)),
        )
        .with_text("{T}: Destroy target creature. It can't be regenerated."),
    )
}
