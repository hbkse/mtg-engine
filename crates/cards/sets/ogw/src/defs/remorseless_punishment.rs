use crate::helpers::*;
use crate::ids::REMORSELESS_PUNISHMENT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Remorseless Punishment: Target opponent loses 5 life unless that player discards two cards or sacrifices a creature or planeswalker of their choice. Repeat this process once.
pub fn card() -> CardDefinition {
    let once = || Effect::PayOrElse {
        payer: PlayerRef::Target(0),
        cost: ResolutionCost::OneOf(vec![
            ResolutionCost::Discard { count: 2 },
            ResolutionCost::Sacrifice {
                filter: creature_or_planeswalker(),
            },
        ]),
        then: None,
        otherwise: Some(Box::new(Effect::LoseLife {
            player: PlayerRef::Target(0),
            amount: Amount::Fixed(5),
        })),
    };
    CardDefinition::sorcery(
        REMORSELESS_PUNISHMENT,
        "Remorseless Punishment",
        "{3}{B}{B}",
    )
    .spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![once(), once()]),
    )
}
