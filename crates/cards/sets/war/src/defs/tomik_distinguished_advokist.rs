use crate::ids::TOMIK_DISTINGUISHED_ADVOKIST;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Tomik, Distinguished Advokist: Flying
// Lands on the battlefield and land cards in graveyards can't be the targets of spells or abilities your opponents control.
// Your opponents can't play land cards from graveyards.
pub fn card() -> CardDefinition {
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    CardDefinition::creature(
        TOMIK_DISTINGUISHED_ADVOKIST,
        "Tomik, Distinguished Advokist",
        "{W}{W}",
        &["Human", "Advisor"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::CantBeTargeted {
        filter: any().with_type(CardType::Land).any_of(vec![
            ObjectFilter::permanent(),
            ObjectFilter::card_in_graveyard(),
        ]),
        spells: Some(ObjectFilter::spell().opponent_controls()),
        abilities: Some(any().opponent_controls()),
    }))
    // Rules 305.1 / 101.2.
    .with_ability(Ability::Static(StaticAbility::cant_play_lands_from(
        Who::Opponent,
        FilterZone::Graveyard,
    )))
}
