use crate::ids::GALVANIC_DISCHARGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Galvanic Discharge: Choose target creature or planeswalker. You get {E}{E}{E} (three energy counters), then you may pay any amount of {E}. Galvanic Discharge deals that much damage to that permanent.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GALVANIC_DISCHARGE, "Galvanic Discharge", "{R}").spell(
        vec![TargetSpec::creature_or_planeswalker()],
        Effect::seq(vec![
            Effect::energy(PlayerRef::Controller, 3),
            // Rules 107.14 / 118.12: any amount, chosen as it resolves;
            // that much is X.
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::AnyAmountOfEnergy,
                then: Some(Box::new(Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::X,
                })),
                otherwise: None,
            },
        ]),
    )
}
