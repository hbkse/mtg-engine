use crate::helpers::*;
use crate::ids::VULSHOK_WAR_BOAR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::ResolutionCost;

// Vulshok War Boar: When this creature enters, sacrifice it unless you sacrifice an artifact.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VULSHOK_WAR_BOAR,
        "Vulshok War Boar",
        "{2}{R}{R}",
        &["Boar", "Beast"],
        5,
        5,
    )
    .with_ability(
        Ability::when_enters(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Sacrifice { filter: artifact() },
            then: None,
            otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
        })
        .with_text("When this creature enters, sacrifice it unless you sacrifice an artifact."),
    )
}
