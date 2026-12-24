use crate::helpers::*;
use crate::ids::SYLVOK_REPLICA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sylvok Replica: {G}, Sacrifice this creature: Destroy target artifact or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SYLVOK_REPLICA, "Sylvok Replica", "{3}", &["Shaman"], 1, 3)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![mana("{G}"), Cost::SacrificeThis],
                vec![TargetSpec::object(artifact_or_enchantment())],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("{G}, Sacrifice this creature: Destroy target artifact or enchantment."),
        )
}
