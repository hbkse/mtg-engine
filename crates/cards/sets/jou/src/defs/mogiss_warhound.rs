use crate::ids::MOGISS_WARHOUND;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Mogis's Warhound: Bestow {2}{R} (If you cast this card for its bestow cost, it's an Aura spell with enchant creature. It becomes a creature again if it's not attached.)
// This creature attacks each combat if able.
// Enchanted creature gets +2/+2 and attacks each combat if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOGISS_WARHOUND,
        "Mogis's Warhound",
        "{1}{R}",
        &["Dog"],
        2,
        2,
    )
    .also_type(CardType::Enchantment)
    .bestow("{2}{R}")
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
}
