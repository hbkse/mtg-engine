use crate::ids::EREBOSS_INTERVENTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Erebos's Intervention: Choose one —
// • Target creature gets -X/-X until end of turn. You gain X life.
// • Exile up to twice X target cards from graveyards.
pub fn card() -> CardDefinition {
    let minus_x = || Amount::Scaled(Box::new(Amount::X), -1);
    CardDefinition::instant(EREBOSS_INTERVENTION, "Erebos's Intervention", "{X}{B}").modal(vec![
        (
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::Target(0),
                    power: minus_x(),
                    toughness: minus_x(),
                },
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::X,
                },
            ]),
        ),
        (
            vec![
                TargetSpec::object(ObjectFilter::card_in_graveyard())
                    .up_to(Amount::Scaled(Box::new(Amount::X), 2)),
            ],
            Effect::exile(Objects::EachTarget),
        ),
    ])
}
