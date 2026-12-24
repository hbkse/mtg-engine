use crate::ids::COMA_VEIL;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Coma Veil: Enchant artifact or creature
// Enchanted permanent doesn't untap during its controller's untap step.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        COMA_VEIL,
        "Coma Veil",
        "{4}{U}",
        ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Creature]),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::DoesntUntap,
    }))
}
