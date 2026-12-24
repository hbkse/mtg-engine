use crate::helpers::*;
use crate::ids::GOBLIN_REPLICA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Goblin Replica: {3}{R}, Sacrifice this creature: Destroy target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GOBLIN_REPLICA, "Goblin Replica", "{3}", &["Goblin"], 2, 2)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![mana("{3}{R}"), Cost::SacrificeThis],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Artifact),
                )],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("{3}{R}, Sacrifice this creature: Destroy target artifact."),
        )
}
