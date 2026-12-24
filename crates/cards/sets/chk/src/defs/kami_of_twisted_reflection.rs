use crate::helpers::*;
use crate::ids::KAMI_OF_TWISTED_REFLECTION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Kami of Twisted Reflection: Sacrifice this creature: Return target creature you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KAMI_OF_TWISTED_REFLECTION,
        "Kami of Twisted Reflection",
        "{1}{U}{U}",
        &["Spirit"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::object(creatures_you_control())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text(
            "Sacrifice this creature: Return target creature you control to its owner's hand.",
        ),
    )
}
