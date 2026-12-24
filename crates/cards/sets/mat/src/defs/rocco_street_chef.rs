use crate::helpers::*;
use crate::ids::ROCCO_STREET_CHEF;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayTerms, PlayUntil, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Rocco, Street Chef: At the beginning of your end step, each player exiles the top card of their library. Until your next end step, each player may play the card they exiled this way.
// Whenever a player plays a land from exile or casts a spell from exile, you put a +1/+1 counter on target creature and create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROCCO_STREET_CHEF,
        "Rocco, Street Chef",
        "{R}{G}{W}",
        &["Elf", "Druid"],
        2,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::You),
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::seq(vec![
                    Effect::exile(Objects::TopOfLibrary {
                        of: PlayerRef::ThatPlayer,
                        count: Box::new(Amount::Fixed(1)),
                    }).named("exiled"),
                    // Rule 611.2a: until Rocco's controller's next end
                    // step, for every player's card.
                    Effect::MayPlay {
                        what: Objects::named("exiled"),
                        choose: None,
                        until: PlayUntil::YourNextEndStep,
                        free: false,
                        cast_only: false,
                        terms: PlayTerms {
                            player: Some(PlayerRef::ThatPlayer),
                            ..Default::default()
                        },
                    },
                ])),
            },
        )
        .with_text("At the beginning of your end step, each player exiles the top card of their library. Until your next end step, each player may play the card they exiled this way."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::On(
                    EventFilter::new(EventKind::LandPlayed)
                        .by(Who::Any)
                        .from(FilterZone::Exile),
                ),
                Trigger::casts(Who::Any, ObjectFilter::spell().cast_from(FilterZone::Exile)),
            ]),
            vec![TargetSpec::object(ObjectFilter::creature())],
            Effect::seq(vec![plus_one_counter_on(Objects::Target(0)), create_food()]),
        )
        .with_text("Whenever a player plays a land from exile or casts a spell from exile, you put a +1/+1 counter on target creature and create a Food token."),
    )
}
