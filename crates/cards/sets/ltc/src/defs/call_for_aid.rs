use crate::helpers::*;
use crate::ids::CALL_FOR_AID;
use mtg_engine_core::ability::{Keyword, Restriction, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Call for Aid: Gain control of all creatures target opponent controls until end of turn. Untap those creatures. They gain haste until end of turn. You can't attack that player this turn. You can't sacrifice those creatures this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CALL_FOR_AID, "Call for Aid", "{4}{R}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::call(
                "those",
                Objects::Matching(ObjectFilter::creature().controlled_by_target(0)),
            ),
            Effect::GainControl {
                what: Objects::named("those"),
                player: PlayerRef::Controller,
                until_end_of_turn: true,
            },
            Effect::Untap(Objects::named("those")),
            Effect::gain_keyword(Objects::named("those"), Keyword::Haste),
            // Rule 611.2c: any creature you attack with, those that arrive
            // later too. Two players: that player is your opponent; their
            // planeswalkers may be attacked (508.1b).
            Effect::player_gets(
                PlayerRef::Controller,
                StaticAbility::Restriction {
                    filter: creatures_you_control(),
                    restriction: Restriction::cant_attack_player(Who::Opponent),
                },
            ),
            // "You can't": only while you're the one who would.
            Effect::rule_about(Objects::named("those"), |those| {
                StaticAbility::Restriction {
                    filter: those.you_control(),
                    restriction: Restriction::CantBeSacrificed,
                }
            }),
        ]),
    )
}
