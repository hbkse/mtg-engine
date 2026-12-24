use crate::ids::ENCRUST;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Encrust: Enchant artifact or creature
// Enchanted permanent doesn't untap during its controller's untap step and its activated abilities can't be activated.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ENCRUST,
        "Encrust",
        "{1}{U}{U}",
        ObjectFilter::permanent()
            .with_type(CardType::Artifact)
            .with_type(CardType::Creature),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::DoesntUntap,
    }))
    // Mana abilities included (rule 602.5).
    .with_ability(Ability::Static(StaticAbility::cant_be_activated(
        ObjectFilter::attached(),
    )))
}
