use crate::helpers::*;
use crate::ids::NEUROK_REPLICA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Neurok Replica: {1}{U}, Sacrifice this creature: Return target creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NEUROK_REPLICA, "Neurok Replica", "{3}", &["Wizard"], 1, 4)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![mana("{1}{U}"), Cost::SacrificeThis],
                vec![TargetSpec::creature()],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text(
                "{1}{U}, Sacrifice this creature: Return target creature to its owner's hand.",
            ),
        )
}
