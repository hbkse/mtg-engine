use crate::ids::THRUN_BREAKER_OF_SILENCE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::mana::Color::Green;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Thrun, Breaker of Silence: This spell can't be countered.
// Trample
// Thrun can't be the target of nongreen spells your opponents control or abilities from nongreen sources your opponents control.
// During your turn, Thrun has indestructible.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THRUN_BREAKER_OF_SILENCE,
        "Thrun, Breaker of Silence",
        "{3}{G}{G}",
        &["Troll", "Shaman"],
        5,
        5,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell().this(),
    )))
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::Static(StaticAbility::CantBeTargeted {
        filter: ObjectFilter::attached_self(),
        spells: Some(ObjectFilter::spell().not_color(Green).opponent_controls()),
        abilities: Some(
            ObjectFilter::in_zone(FilterZone::Any)
                .not_color(Green)
                .opponent_controls(),
        ),
    }))
    .with_ability(Ability::as_long_as(
        Condition::YourTurn,
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Indestructible)),
        },
    ))
}
