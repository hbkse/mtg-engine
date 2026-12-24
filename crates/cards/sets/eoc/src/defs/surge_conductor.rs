use crate::ids::SURGE_CONDUCTOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Surge Conductor: Whenever another nontoken artifact you control enters, proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SURGE_CONDUCTOR, "Surge Conductor", "{3}", &["Robot"], 3, 2)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::triggered(
                Trigger::enters(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .token(false)
                        .you_control()
                        .other(),
                ),
                vec![],
                Effect::Proliferate,
            )
            .with_text("Whenever another nontoken artifact you control enters, proliferate."),
        )
}
