use crate::ids::CYCLOPS_SUPERCONDUCTOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, DamageTo, Effect, Objects, PlayerRef, Quantity, ResolutionCost,
};
use mtg_engine_core::target::TargetSpec;

// Cyclops Superconductor: Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// When this creature enters, you get {E}{E}{E} (three energy counters).
// When this creature dies, you may pay {E}{E}{E}. When you do, this creature deals damage equal to its power to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CYCLOPS_SUPERCONDUCTOR, "Cyclops Superconductor", "{1}{U}{R}", &["Cyclops", "Wizard"], 2, 2)
        .with_ability(Ability::prowess())
        .with_ability(
            Ability::when_enters(Effect::energy(PlayerRef::Controller, 3))
                .with_text("When this creature enters, you get {E}{E}{E} (three energy counters)."),
        )
        .with_ability(
            Ability::when_dies(Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Energy {
                    amount: Amount::Fixed(3),
                },
                // Rule 608.2h: its power as it last existed on the
                // battlefield.
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::any_target()],
                    effect: Box::new(Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Target(0),
                        amount: Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Power,
                        },
                    }),
                })),
                otherwise: None,
            })
            .with_text("When this creature dies, you may pay {E}{E}{E}. When you do, this creature deals damage equal to its power to any target."),
        )
}
