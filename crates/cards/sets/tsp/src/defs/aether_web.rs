use crate::ids::AETHER_WEB;
use mtg_engine_core::ability::{Ability, Evasion, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Aether Web: Flash (You may cast this spell any time you could cast an instant.)
// Enchant creature
// Enchanted creature gets +1/+1, has reach, and can block creatures with shadow as though they didn't have shadow. (Creatures with reach can block creatures with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(AETHER_WEB, "Aether Web", "{1}{G}", ObjectFilter::creature())
        .with_keywords(&[Keyword::Flash])
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Reach))
        // Rules 509.1b / 702.28b.
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::BlockAsThoughAttackersLacked(Evasion::Shadow),
        }))
}
