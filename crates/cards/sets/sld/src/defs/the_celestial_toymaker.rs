use crate::ids::THE_CELESTIAL_TOYMAKER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, CardSource, Effect, Objects, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// The Celestial Toymaker: Whenever The Celestial Toymaker attacks, look at the top three cards of your library. Exile any number of them in a face-down pile and the rest in a face-up pile. Defending player chooses one of those piles. Put that pile into your hand.
// At the beginning of each end step, each opponent loses 2 life for each spell or ability that caused one or more players to guess or to group cards or permanents into a pile this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_CELESTIAL_TOYMAKER,
        "The Celestial Toymaker",
        "{W}{U}{B}",
        &["Rogue", "Artificer"],
        2,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                Effect::Call {
                    name: "looked".into(),
                    what: Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(Amount::Fixed(3)),
                    },
                },
                // Rule 700.3: the first pile is the face-down one.
                Effect::separate_piles(
                    CardSource::TopOfLibrary(3),
                    PlayerRef::DefendingPlayer,
                    CardDestination::Stay,
                    CardDestination::Stay,
                )
                .face_down_pile()
                .pile_chosen_later()
                .named("down"),
                Effect::ExileFaceDown(Objects::named("down")).named("face down"),
                Effect::exile(Objects::Matching(
                    ObjectFilter::card_in_library().among(Objects::named("looked")),
                ))
                .named("face up"),
                Effect::ChoosePile {
                    piles: [Objects::named("face down"), Objects::named("face up")],
                    chooser: PlayerRef::DefendingPlayer,
                    chosen: CardDestination::Hand,
                    // The other pile stays in exile.
                    other: CardDestination::Stay,
                    add_to_chosen: false,
                },
            ]),
        )
        .with_text("Whenever The Celestial Toymaker attacks, look at the top three cards of your library. Exile any number of them in a face-down pile and the rest in a face-up pile. Defending player chooses one of those piles. Put that pile into your hand."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::Any),
            vec![],
            Effect::LoseLife {
                player: PlayerRef::EachOpponent,
                amount: Amount::Scaled(
                    Box::new(Amount::count_this_turn(
                        EventFilter::guessed_or_made_piles(),
                    )),
                    2,
                ),
            },
        )
        .with_text("At the beginning of each end step, each opponent loses 2 life for each spell or ability that caused one or more players to guess or to group cards or permanents into a pile this turn."),
    )
}
