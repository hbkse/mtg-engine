use crate::helpers::*;
use crate::ids::DACK_FAYDEN;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dack Fayden: +1: Target player draws two cards, then discards two cards.
// −2: Gain control of target artifact.
// −6: You get an emblem with "Whenever you cast a spell that targets one or more permanents, gain control of those permanents."
pub fn card() -> CardDefinition {
    let gain_control = |what: Objects| Effect::GainControl {
        what,
        player: PlayerRef::Controller,
        until_end_of_turn: false,
    };
    CardDefinition::planeswalker(DACK_FAYDEN, "Dack Fayden", "{1}{U}{R}", "Dack", 3)
        .legendary()
        .with_ability(
            Ability::loyalty(
                1,
                vec![TargetSpec::player()],
                player_draws_then_discards(PlayerRef::Target(0), 2, 2),
            )
            .with_text("+1: Target player draws two cards, then discards two cards."),
        )
        .with_ability(
            Ability::loyalty(
                -2,
                vec![TargetSpec::object(artifact())],
                gain_control(Objects::Target(0)),
            )
            .with_text("−2: Gain control of target artifact."),
        )
        .with_ability(
            Ability::loyalty(
                -6,
                vec![],
                Effect::CreateEmblem {
                    player: PlayerRef::Controller,
                    abilities: vec![
                        Ability::triggered(
                            Trigger::casts(
                                Who::You,
                                ObjectFilter::spell().targeting(ObjectFilter::permanent()),
                            ),
                            vec![],
                            // "Those permanents" are the spell's targets (rule 115.1).
                            gain_control(Objects::Matching(
                                ObjectFilter::permanent().targeted_by(Objects::Triggering),
                            )),
                        )
                        .with_text("Whenever you cast a spell that targets one or more permanents, gain control of those permanents."),
                    ],
                },
            )
            .with_text("−6: You get an emblem with \"Whenever you cast a spell that targets one or more permanents, gain control of those permanents.\""),
        )
}
