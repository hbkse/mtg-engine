use crate::ids::WILL_RIKER_FIRST_IN_THE_FIELD;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Will Riker, First in the Field: At the beginning of combat on your turn, reveal cards from the top of your library until you reveal two land cards. Put those land cards onto the battlefield and the rest on the bottom of your library in a random order. Sacrifice those lands at the beginning of your next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WILL_RIKER_FIRST_IN_THE_FIELD,
        "Will Riker, First in the Field",
        "{3}{R}",
        &["Human", "Officer"],
        4,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::seq(vec![
                Effect::RevealUntil {
                    player: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    count: Some(Amount::Fixed(2)),
                    choose: None,
                }.named("revealed"),
                // Rule 603.7c: the lands put onto the battlefield are fixed
                // as the delayed trigger is created.
                Effect::delayed(
                    DelayedAt::NextEndStepOf(PlayerRef::Controller),
                    Effect::sacrifice(Objects::named("revealed")),
                ),
            ]),
        )
        .with_text("At the beginning of combat on your turn, reveal cards from the top of your library until you reveal two land cards. Put those land cards onto the battlefield and the rest on the bottom of your library in a random order. Sacrifice those lands at the beginning of your next end step."),
    )
}
