use crate::ids::EMERITUS_OF_WOE_DEMONIC_TUTOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Emeritus of Woe: This creature enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so unprepares it.)
// At the beginning of your end step, if two or more creatures died this turn, this creature becomes prepared.
// // Demonic Tutor: Search your library for a card, put that card into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EMERITUS_OF_WOE_DEMONIC_TUTOR,
        "Emeritus of Woe",
        "{3}{B}",
        &["Vampire", "Warlock"],
        5,
        4,
    )
    .with_ability(Ability::enters_prepared())
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::AmountAtLeast {
                amount: Amount::creatures_died_this_turn(),
                n: 2,
            },
            vec![],
            Effect::BecomePrepared(Objects::This),
        )
        .with_text("At the beginning of your end step, if two or more creatures died this turn, this creature becomes prepared."),
    )
    .with_prepare_spell(
        CardDefinition::sorcery(EMERITUS_OF_WOE_DEMONIC_TUTOR, "Demonic Tutor", "{1}{B}").spell(
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Library,
                filter: ObjectFilter::card_in_library(),
                // Rule 701.23d: a search for just "a card" finds one if
                // the library has any.
                min: 1,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::ShuffleLibrary,
                together: vec![],
            },
        ),
    )
}
