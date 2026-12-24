use crate::ids::NECROMANCERS_MAGEMARK;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Necromancer's Magemark: Enchant creature
// Creatures you control that are enchanted get +1/+1.
// If a creature you control that's enchanted would die, return it to its owner's hand instead.
pub fn card() -> CardDefinition {
    let enchanted_creatures = || ObjectFilter::creature().you_control().enchanted(true);
    CardDefinition::aura(
        NECROMANCERS_MAGEMARK,
        "Necromancer's Magemark",
        "{2}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(enchanted_creatures(), 1, 1))
    // Rule 614.1a: it never reaches a graveyard (ruling: haunt doesn't
    // trigger); its Auras go to their owners' graveyards.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::PutIntoGraveyard {
            what: enchanted_creatures(),
        },
        instead: Instead::ReturnToHand,
    }))
}
