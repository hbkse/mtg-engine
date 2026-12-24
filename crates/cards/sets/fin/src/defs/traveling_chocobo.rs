use crate::ids::TRAVELING_CHOCOBO;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Traveling Chocobo: You may look at the top card of your library any time.
// You may play lands and cast Bird spells from the top of your library.
// If a land or Bird you control entering the battlefield causes a triggered ability of a permanent you control to trigger, that ability triggers an additional time.
pub fn card() -> CardDefinition {
    let top = || {
        ObjectFilter::card_in_library()
            .you_control()
            .top_of_library()
    };
    let play_from_top = |filter: ObjectFilter, cast_only: bool| {
        Ability::Static(StaticAbility::MayPlay {
            exiled_instead_of_graveyard: false,
            filter,
            cast_only,
            free: false,
            once_per_type: false,
            condition: None,
            additional_costs: vec![],
            life_for_mana_value: false,
        })
    };
    CardDefinition::creature(
        TRAVELING_CHOCOBO,
        "Traveling Chocobo",
        "{2}{G}",
        &["Bird"],
        3,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::MayLookAtTopOfLibrary))
    // Rule 305.1: playing lands from the top of the library.
    .with_ability(play_from_top(top().with_type(CardType::Land), false))
    .with_ability(play_from_top(top().subtype("Bird"), true))
    // Rule 603.2d.
    .with_ability(Ability::Static(
        StaticAbility::triggers_additional_time_caused_by(
            ObjectFilter::permanent().you_control(),
            EventFilter::enters(ObjectFilter::permanent().you_control().any_of(vec![
                ObjectFilter::permanent().with_type(CardType::Land),
                ObjectFilter::permanent().subtype("Bird"),
            ])),
        ),
    ))
}
