use crate::ids::SOKKA_BOLD_BOOMERANGER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Sokka, Bold Boomeranger: When Sokka enters, discard up to two cards, then draw that many cards.
// Whenever you cast an artifact or Lesson spell, put a +1/+1 counter on Sokka.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOKKA_BOLD_BOOMERANGER,
        "Sokka, Bold Boomeranger",
        "{U}{R}",
        &["Human", "Warrior", "Ally"],
        1,
        1,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::seq(vec![
                Effect::DiscardAnyNumber {
                    player: PlayerRef::Controller,
                    max: Some(Amount::Fixed(2)),
                }
                .named("discarded"),
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::named("discarded"),
                },
            ]),
        )
        .with_text("When Sokka enters, discard up to two cards, then draw that many cards."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell().any_of(vec![
                    ObjectFilter::spell().with_type(CardType::Artifact),
                    ObjectFilter::spell().subtype("Lesson"),
                ]),
            ),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever you cast an artifact or Lesson spell, put a +1/+1 counter on Sokka."),
    )
}
