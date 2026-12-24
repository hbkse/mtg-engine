use crate::ids::THE_SECOND_DOCTOR;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, ForAsLongAs, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// The Second Doctor: Players have no maximum hand size.
// How Civil of You — At the beginning of your end step, each player may draw a card. Each opponent who does can't attack you or permanents you control during their next turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THE_SECOND_DOCTOR, "The Second Doctor", "{2}{W}{U}", &["Time Lord", "Doctor"], 2, 4)
        .legendary()
        .with_ability(Ability::Static(StaticAbility::ForPlayers {
            players: ControllerFilter::Any,
            ability: Box::new(StaticAbility::NoMaximumHandSize),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                // Rule 101.4: each decides in APNAP order.
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::ChosenBy {
                        chooser: PlayerRef::ThatPlayer,
                        // Rule 118.12: "who does" is who chose to, whatever
                        // the draw was replaced with.
                        effect: Box::new(Effect::Optional {
                            effect: Box::new(Effect::seq(vec![
                                Effect::DrawCards {
                                    player: PlayerRef::ThatPlayer,
                                    count: Amount::Fixed(1),
                                },
                                Effect::when(
                                    Condition::Not(Box::new(Condition::SamePlayer(
                                        PlayerRef::ThatPlayer,
                                        PlayerRef::Controller,
                                    ))),
                                    // Rules 508.1c / 611.2c: creatures they
                                    // get later can't either.
                                    Effect::ForAsLongAs {
                                        condition: ForAsLongAs::DuringNextTurn(PlayerRef::ThatPlayer),
                                        effect: Box::new(Effect::restrict(
                                            Objects::Matching(
                                                ObjectFilter::creature().controlled_by_that_player(),
                                            ),
                                            Restriction::cant_attack_player_or_planeswalkers(Who::You),
                                        )),
                                    },
                                ),
                            ])),
                        }),
                    }),
                },
            )
            .with_text("How Civil of You — At the beginning of your end step, each player may draw a card. Each opponent who does can't attack you or permanents you control during their next turn."),
        )
}
