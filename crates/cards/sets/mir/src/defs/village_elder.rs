use crate::helpers::*;
use crate::ids::VILLAGE_ELDER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Village Elder: {G}, {T}, Sacrifice a Forest: Regenerate target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VILLAGE_ELDER,
        "Village Elder",
        "{G}",
        &["Human", "Druid"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{G}"),
                Cost::Tap,
                Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Forest").you_control()),
            ],
            vec![TargetSpec::creature()],
            Effect::regenerate(Objects::Target(0)),
        )
        .with_text("{G}, {T}, Sacrifice a Forest: Regenerate target creature."),
    )
}
