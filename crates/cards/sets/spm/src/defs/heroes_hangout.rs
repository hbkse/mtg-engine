use crate::helpers::*;
use crate::ids::HEROES_HANGOUT;
use mtg_engine_core::ability::Keyword::FirstStrike;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayUntil};
use mtg_engine_core::target::TargetSpec;

// Heroes' Hangout: Choose one —
// • Date Night — Exile the top two cards of your library. Choose one of them. Until the end of your next turn, you may play that card.
// • Patrol Night — One or two target creatures each get +1/+0 and gain first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HEROES_HANGOUT, "Heroes' Hangout", "{R}").modal(vec![
        (
            vec![],
            may_play_top(2, Some(1), PlayUntil::EndOfYourNextTurn),
        ),
        (
            vec![TargetSpec::creature(), TargetSpec::creature().optional()],
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::EachTarget,
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(0),
                },
                Effect::gain_keyword(Objects::EachTarget, FirstStrike),
            ]),
        ),
    ])
}
