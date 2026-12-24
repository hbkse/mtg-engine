use crate::helpers::*;
use crate::ids::LOCUST_SWARM;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Locust Swarm: Flying
// {G}: Regenerate this creature.
// {G}: Untap this creature. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LOCUST_SWARM, "Locust Swarm", "{3}{G}", &["Insect"], 1, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::activated(vec![mana("{G}")], vec![], Effect::regenerate(Objects::This))
                .with_text("{G}: Regenerate this creature."),
        )
        .with_ability(
            Ability::activated_once_per_turn(
                vec![mana("{G}")],
                vec![],
                Effect::Untap(Objects::This),
            )
            .with_text("{G}: Untap this creature. Activate only once each turn."),
        )
}
