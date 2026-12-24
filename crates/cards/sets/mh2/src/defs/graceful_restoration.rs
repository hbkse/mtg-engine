use crate::helpers::creature_card_in_your_graveyard;
use crate::ids::GRACEFUL_RESTORATION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Graceful Restoration: Choose one —
// • Return target creature card from your graveyard to the battlefield with an additional +1/+1 counter on it.
// • Return up to two target creature cards with power 2 or less from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GRACEFUL_RESTORATION, "Graceful Restoration", "{3}{W}{B}").modal(vec![
        (
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![(CounterKind::PlusOnePlusOne, Amount::Fixed(1))],
            },
        ),
        (
            vec![
                TargetSpec::object(creature_card_in_your_graveyard().max_power(2))
                    .up_to(Amount::Fixed(2)),
            ],
            Effect::put_onto_battlefield(Objects::EachTarget),
        ),
    ])
}
