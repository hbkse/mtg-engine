use crate::ids::INERTIA_BUBBLE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::target::ObjectFilter;

// Inertia Bubble: Enchant artifact
// Enchanted artifact doesn't untap during its controller's untap step.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        INERTIA_BUBBLE,
        "Inertia Bubble",
        "{1}{U}",
        ObjectFilter::permanent().with_type(CardType::Artifact),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::DoesntUntap,
    }))
}
