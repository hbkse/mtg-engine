use crate::helpers::*;
use crate::ids::HORNET_CANNON;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Hornet Cannon: {3}, {T}: Create a 1/1 colorless Insect artifact creature token with flying and haste named Hornet. Destroy it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(HORNET_CANNON, "Hornet Cannon", "{4}").with_ability(
        Ability::activated(
            vec![mana("{3}"), Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("dde", token_ids::HORNET), 1).named("token"),
                at_next_end_step(Effect::Destroy(Objects::named("token"))),
            ]),
        )
        .with_text("{3}, {T}: Create a 1/1 colorless Insect artifact creature token with flying and haste named Hornet. Destroy it at the beginning of the next end step."),
    )
}
