use crate::ids::SUFFER_THE_PAST;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Suffer the Past: Exile X target cards from target player's graveyard. For each card exiled this way, that player loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    let exiled = || Amount::Aggregate {
        over: Objects::named("exiled"),
        what: Aggregate::Count,
    };
    CardDefinition::instant(SUFFER_THE_PAST, "Suffer the Past", "{X}{B}").spell(
        vec![
            TargetSpec::player(),
            TargetSpec::object(
                ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::TargetPlayer(0)),
            )
            .exactly(Amount::X),
        ],
        Effect::seq(vec![
            Effect::exile(Objects::EachTarget).named("exiled"),
            Effect::LoseLife {
                player: PlayerRef::Target(0),
                amount: exiled(),
            },
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: exiled(),
            },
        ]),
    )
}
