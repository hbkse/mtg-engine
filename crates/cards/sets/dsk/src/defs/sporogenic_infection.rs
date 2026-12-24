use crate::ids::SPOROGENIC_INFECTION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Predicate, SourceRelation, TargetSpec};

// Sporogenic Infection: Enchant creature
// When this Aura enters, target player sacrifices a creature of their choice other than enchanted creature.
// When enchanted creature is dealt damage, destroy it.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SPOROGENIC_INFECTION,
        "Sporogenic Infection",
        "{1}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::player()],
            Effect::PlayerSacrifices {
                player: PlayerRef::Target(0),
                filter: ObjectFilter::creature().with(Predicate::Not(Box::new(
                    Predicate::Source(SourceRelation::EnchantedOrEquipped),
                ))),
                count: Amount::Fixed(1),
            },
        )
        .with_text("When this Aura enters, target player sacrifices a creature of their choice other than enchanted creature."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached()),
            vec![],
            Effect::Destroy(Objects::Triggering),
        )
        .with_text("When enchanted creature is dealt damage, destroy it."),
    )
}
