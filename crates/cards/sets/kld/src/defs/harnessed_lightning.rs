use crate::ids::HARNESSED_LIGHTNING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Harnessed Lightning: Choose target creature. You get {E}{E}{E} (three energy counters), then you may pay any amount of {E}. Harnessed Lightning deals that much damage to that creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HARNESSED_LIGHTNING, "Harnessed Lightning", "{1}{R}").spell(
        vec![TargetSpec::creature()],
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
