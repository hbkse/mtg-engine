use crate::helpers::*;
use crate::ids::EIDOLON_OF_COUNTLESS_BATTLES;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Eidolon of Countless Battles: Bestow {2}{W}{W} (If you cast this card for its bestow cost, it's an Aura spell with enchant creature. It becomes a creature again if it's not attached.)
// This creature and enchanted creature each get +1/+1 for each creature you control and +1/+1 for each Aura you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EIDOLON_OF_COUNTLESS_BATTLES,
        "Eidolon of Countless Battles",
        "{1}{W}{W}",
        &["Spirit"],
        0,
        0,
    )
    .also_type(CardType::Enchantment)
    .bestow("{2}{W}{W}")
    // Rule 613.4c: "+1/+1 for each creature you control and +1/+1 for
    // each Aura you control" is the sum of two bonuses, each counted.
    // Rule 702.103b: bestowed, it isn't a creature, so only the
    // enchanted creature gets them.
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::creature().any_of(vec![
            ObjectFilter::creature().this(),
            ObjectFilter::attached(),
        ]),
        power: count(creatures_you_control()),
        toughness: count(creatures_you_control()),
    }))
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::creature().any_of(vec![
            ObjectFilter::creature().this(),
            ObjectFilter::attached(),
        ]),
        power: count(ObjectFilter::permanent().subtype("Aura").you_control()),
        toughness: count(ObjectFilter::permanent().subtype("Aura").you_control()),
    }))
}
