use crate::helpers::*;
use crate::ids::SILVER_BOLT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Silver Bolt: {3}, {T}, Sacrifice this artifact: It deals 3 damage to target creature. If a Werewolf is dealt damage this way, destroy it.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SILVER_BOLT, "Silver Bolt", "{1}").with_ability(
        Ability::activated(
            vec![mana("{3}"), Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::damage(3, 0).named("damaged"), Effect::Destroy(Objects::Matching(ObjectFilter::permanent().subtype("Werewolf").among(Objects::named("damaged")))),
            ]),
        )
        .with_text("{3}, {T}, Sacrifice this artifact: It deals 3 damage to target creature. If a Werewolf is dealt damage this way, destroy it."),
    )
}
