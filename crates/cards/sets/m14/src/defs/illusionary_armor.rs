use crate::ids::ILLUSIONARY_ARMOR;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Illusionary Armor: Enchant creature
// Enchanted creature gets +4/+4.
// When enchanted creature becomes the target of a spell or ability, sacrifice this Aura.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ILLUSIONARY_ARMOR,
        "Illusionary Armor",
        "{4}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 4, 4))
    .with_ability(
        Ability::triggered(
            Trigger::targeted(ObjectFilter::attached(), Who::Any),
            vec![],
            Effect::sacrifice(Objects::Matching(ObjectFilter::attached_self())),
        )
        .with_text(
            "When enchanted creature becomes the target of a spell or ability, sacrifice this Aura.",
        ),
    )
}
