use crate::ids::TERRITORIAL_AETHERKITE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Territorial Aetherkite: Flying, haste
// When this creature enters, you get {E}{E} (two energy counters). Then you may pay one or more {E}. When you do, this creature deals that much damage to each other creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TERRITORIAL_AETHERKITE,
        "Territorial Aetherkite",
        "{4}{R}{R}",
        &["Cat", "Dragon"],
        6,
        5,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Haste])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::energy(PlayerRef::Controller, 2),
            // Rules 107.14 / 603.12: "that much" is the amount paid.
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::AnyAmountOfEnergy,
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![],
                    effect: Box::new(Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Each(ObjectFilter::creature().other()),
                        amount: Amount::X,
                    }),
                })),
                otherwise: None,
            },
        ]))
        .with_text("When this creature enters, you get {E}{E} (two energy counters). Then you may pay one or more {E}. When you do, this creature deals that much damage to each other creature."),
    )
}
