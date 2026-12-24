use crate::ids::ABSOLVER_THRULL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Absolver Thrull: Haunt (When this creature dies, exile it haunting target creature.)
// When this creature enters or the creature it haunts dies, destroy target enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ABSOLVER_THRULL,
        "Absolver Thrull",
        "{3}{W}",
        &["Thrull", "Cleric"],
        2,
        3,
    )
    .with_ability(Ability::haunt())
    .when_enters_or_haunted_dies(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Enchantment),
        )],
        Effect::Destroy(Objects::Target(0)),
        "When this creature enters or the creature it haunts dies, destroy target enchantment.",
    )
}
