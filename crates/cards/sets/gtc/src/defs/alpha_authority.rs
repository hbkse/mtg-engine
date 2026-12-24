use crate::ids::ALPHA_AUTHORITY;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Alpha Authority: Enchant creature
// Enchanted creature has hexproof and can't be blocked by more than one creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ALPHA_AUTHORITY,
        "Alpha Authority",
        "{1}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Hexproof))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::MaxBlockers(1),
    }))
}
