use crate::ids::BOUNTY_AGENT;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Vigilance};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bounty Agent: Vigilance
// {T}, Sacrifice this creature: Destroy target legendary permanent that's an artifact, creature, or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOUNTY_AGENT,
        "Bounty Agent",
        "{1}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .supertype(Supertype::Legendary)
                    .any_type(&[CardType::Artifact, CardType::Creature, CardType::Enchantment]),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{T}, Sacrifice this creature: Destroy target legendary permanent that's an artifact, creature, or enchantment."),
    )
}
