use crate::ids::VOLTAIC_BRAWLER;
use mtg_engine_core::ability::{Ability, Keyword::Trample, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};

// Voltaic Brawler: When this creature enters, you get {E}{E} (two energy counters).
// Whenever this creature attacks, you may pay {E}. If you do, it gets +1/+1 and gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VOLTAIC_BRAWLER,
        "Voltaic Brawler",
        "{R}{G}",
        &["Human", "Warrior"],
        3,
        2,
    )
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
                    amount: Amount::Fixed(1),
                },
                then: Some(Box::new(Effect::seq(vec![
                    Effect::pump_self(1, 1),
                    Effect::gain_keyword(Objects::This, Trample),
                ]))),
                otherwise: None,
            },
        )
        .with_text("Whenever this creature attacks, you may pay {E}. If you do, it gets +1/+1 and gains trample until end of turn."),
    )
}
