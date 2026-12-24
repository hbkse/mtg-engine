use crate::helpers::plus_counter;
use crate::ids::GURU_PATHIK;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Guru Pathik: When Guru Pathik enters, look at the top five cards of your library. You may reveal a Lesson, Saga, or Shrine card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
// Whenever you cast a Lesson, Saga, or Shrine spell, put a +1/+1 counter on another target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GURU_PATHIK,
        "Guru Pathik",
        "{2}{G/U}{G/U}",
        &["Human", "Monk", "Ally"],
        2,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(5),
                filter: ObjectFilter::card_in_library()
                    .subtype("Lesson")
                    .subtype("Saga")
                    .subtype("Shrine"),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            },
        )
        .with_text("When Guru Pathik enters, look at the top five cards of your library. You may reveal a Lesson, Saga, or Shrine card from among them and put it into your hand. Put the rest on the bottom of your library in a random order."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(
                ObjectFilter::spell()
                    .subtype("Lesson")
                    .subtype("Saga")
                    .subtype("Shrine"),
            ),
            vec![TargetSpec::creature().you_control().other()],
            plus_counter(0),
        )
        .with_text("Whenever you cast a Lesson, Saga, or Shrine spell, put a +1/+1 counter on another target creature you control."),
    )
}
