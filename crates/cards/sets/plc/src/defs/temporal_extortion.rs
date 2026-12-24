use crate::ids::TEMPORAL_EXTORTION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};

// Temporal Extortion: When you cast this spell, any player may pay half their life, rounded up. If a player does, counter Temporal Extortion.
// Take an extra turn after this one.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TEMPORAL_EXTORTION, "Temporal Extortion", "{B}{B}{B}{B}")
        .with_ability(
            Ability::triggered(
                Trigger::you_cast_this_spell(),
                vec![],
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::PayOrElse {
                        payer: PlayerRef::ThatPlayer,
                        cost: ResolutionCost::Life {
                            // Rule 107.1a: rounded up.
                            amount: Amount::Half {
                                of: Box::new(Amount::LifeOf(PlayerRef::ThatPlayer)),
                                round_up: true,
                            },
                        },
                        then: Some(Box::new(Effect::counter(Objects::Triggering))),
                        otherwise: None,
                    }),
                },
            )
            .with_text("When you cast this spell, any player may pay half their life, rounded up. If a player does, counter Temporal Extortion."),
        )
        .spell(
            vec![],
            Effect::ExtraTurn {
                player: PlayerRef::Controller,
                rules: vec![],
            },
        )
}
