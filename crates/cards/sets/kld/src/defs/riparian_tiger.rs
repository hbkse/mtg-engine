use crate::ids::RIPARIAN_TIGER;
use mtg_engine_core::ability::{Ability, Keyword::Trample, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};

// Riparian Tiger: Trample
// When this creature enters, you get {E}{E} (two energy counters).
// Whenever this creature attacks, you may pay {E}{E}. If you do, it gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RIPARIAN_TIGER, "Riparian Tiger", "{3}{G}{G}", &["Cat"], 4, 4)
        .with_keywords(&[Trample])
        .with_ability(
            Ability::when_enters(Effect::energy(PlayerRef::Controller, 2))
                .with_text("When this creature enters, you get {E}{E} (two energy counters)."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Energy {
                        amount: Amount::Fixed(2),
                    },
                    then: Some(Box::new(Effect::pump_self(2, 2))),
                    otherwise: None,
                },
            )
            .with_text("Whenever this creature attacks, you may pay {E}{E}. If you do, it gets +2/+2 until end of turn."),
        )
}
