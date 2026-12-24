use crate::ids::FLITTERSTEP_EIDOLON;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Flitterstep Eidolon: Bestow {5}{U} (If you cast this card for its bestow cost, it's an Aura spell with enchant creature. It becomes a creature again if it's not attached.)
// This creature can't be blocked.
// Enchanted creature gets +1/+1 and can't be blocked.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLITTERSTEP_EIDOLON,
        "Flitterstep Eidolon",
        "{1}{U}",
        &["Spirit"],
        1,
        1,
    )
    .also_type(CardType::Enchantment)
    .bestow("{5}{U}")
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantBeBlocked,
    }))
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
}
