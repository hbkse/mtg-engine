use crate::helpers::*;
use crate::ids::LIN_SIVVI_DEFIANT_HERO;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Lin Sivvi, Defiant Hero: {X}, {T}: Search your library for a Rebel permanent card with mana value X or less, put it onto the battlefield, then shuffle.
// {3}: Put target Rebel card from your graveyard on the bottom of your library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIN_SIVVI_DEFIANT_HERO,
        "Lin Sivvi, Defiant Hero",
        "{1}{W}{W}",
        &["Human", "Rebel"],
        1,
        3,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{X}"), Cost::Tap],
            vec![],
            Effect::search_library(
                permanent_card(FilterZone::Library)
                    .subtype("Rebel")
                    .max_mana_value_amount(Amount::X),
                1,
                CardDestination::Battlefield,
            ),
        )
        .with_text("{X}, {T}: Search your library for a Rebel permanent card with mana value X or less, put it onto the battlefield, then shuffle."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}")],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().you_own().subtype("Rebel"),
            )],
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Bottom,
            },
        )
        .with_text("{3}: Put target Rebel card from your graveyard on the bottom of your library."),
    )
}
