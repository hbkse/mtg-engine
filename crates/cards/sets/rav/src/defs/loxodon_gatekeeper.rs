use crate::ids::LOXODON_GATEKEEPER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Loxodon Gatekeeper: Artifacts, creatures, and lands your opponents control enter tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOXODON_GATEKEEPER,
        "Loxodon Gatekeeper",
        "{2}{W}{W}",
        &["Elephant", "Soldier"],
        2,
        3,
    )
    // Rule 614.1c: a replacement effect on how they enter.
    .with_ability(Ability::Static(StaticAbility::EntersTapped {
        filter: ObjectFilter::permanent()
            .with_type(CardType::Artifact)
            .with_type(CardType::Creature)
            .with_type(CardType::Land)
            .opponent_controls(),
    }))
}
