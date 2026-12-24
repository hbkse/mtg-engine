use crate::helpers::*;
use crate::ids::CHANCE_FOR_GLORY;
use mtg_engine_core::ability::{Ability, Keyword::Indestructible};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::state::DelayedAt;

// Chance for Glory: Creatures you control gain indestructible. Take an extra turn after this one. At the beginning of that turn's end step, you lose the game.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CHANCE_FOR_GLORY, "Chance for Glory", "{1}{R}{W}").spell(
        vec![],
        Effect::seq(vec![
            // Indefinitely, for the creatures there as it resolves (ruling).
            Effect::Continuous {
                what: Objects::Matching(creatures_you_control()),
                kind: mtg_engine_core::state::ContinuousEffectKind::GainAbility(Box::new(
                    Ability::Keyword(Indestructible),
                )),
                until_end_of_turn: false,
            },
            Effect::ExtraTurn {
                player: PlayerRef::Controller,
                rules: vec![],
            },
            // Rules 500.7 / 603.7a: tied to that extra turn.
            Effect::Delayed {
                at: DelayedAt::EndStepOfExtraTurn(None),
                effect: Box::new(Effect::LoseGame {
                    player: PlayerRef::Controller,
                }),
                targets: vec![],
                this_turn: false,
            },
        ]),
    )
}
