use crate::ids::DIE_YOUNG;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Die Young: Choose target creature. You get {E}{E} (two energy counters), then you may pay any amount of {E}. The creature gets -1/-1 until end of turn for each {E} paid this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DIE_YOUNG, "Die Young", "{1}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::energy(PlayerRef::Controller, 2),
            // Rules 107.14 / 118.12: any amount, chosen as it resolves.
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::AnyAmountOfEnergy,
                then: Some(Box::new(Effect::Pump {
                    what: Objects::Target(0),
                    power: Amount::Scaled(Box::new(Amount::X), -1),
                    toughness: Amount::Scaled(Box::new(Amount::X), -1),
                })),
                otherwise: None,
            },
        ]),
    )
}
