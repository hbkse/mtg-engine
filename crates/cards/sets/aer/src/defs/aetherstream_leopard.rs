use crate::ids::AETHERSTREAM_LEOPARD;
use mtg_engine_core::ability::{Ability, Keyword::Trample, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};

// Aetherstream Leopard: Trample
// When this creature enters, you get {E} (an energy counter).
// Whenever this creature attacks, you may pay {E}. If you do, it gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AETHERSTREAM_LEOPARD,
        "Aetherstream Leopard",
        "{2}{G}",
        &["Cat"],
        2,
        3,
    )
    .with_keywords(&[Trample])
    .with_ability(
        Ability::when_enters(Effect::energy(PlayerRef::Controller, 1))
            .with_text("When this creature enters, you get {E} (an energy counter)."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Energy {
                    amount: Amount::Fixed(1),
                },
                then: Some(Box::new(Effect::pump_self(2, 0))),
                otherwise: None,
            },
        )
        .with_text("Whenever this creature attacks, you may pay {E}. If you do, it gets +2/+0 until end of turn."),
    )
}
