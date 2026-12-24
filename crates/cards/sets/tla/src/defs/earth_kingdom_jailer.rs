use crate::ids::EARTH_KINGDOM_JAILER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Earth Kingdom Jailer: When this creature enters, exile up to one target artifact, creature, or enchantment an opponent controls with mana value 3 or greater until this creature leaves the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EARTH_KINGDOM_JAILER,
        "Earth Kingdom Jailer",
        "{2}{W}",
        &["Human", "Soldier", "Ally"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![
                TargetSpec::object(
                    ObjectFilter::permanent()
                        .any_type(&[Artifact, Creature, Enchantment])
                        .min_mana_value(3),
                )
                .opponent_controls()
                .optional(),
            ],
            Effect::Exile {
                what: Objects::Target(0),
                until_source_leaves: true,
            },
        )
        .with_text("When this creature enters, exile up to one target artifact, creature, or enchantment an opponent controls with mana value 3 or greater until this creature leaves the battlefield."),
    )
}
