use crate::ids::DUST_CORONA;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Dust Corona: Enchant creature
// Enchanted creature gets +2/+0 and can't be blocked by creatures with flying.
pub fn card() -> CardDefinition {
    CardDefinition::aura(DUST_CORONA, "Dust Corona", "{R}", ObjectFilter::creature())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
        // Rule 509.1b.
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::CantBeBlockedBy(
                ObjectFilter::creature().with_keyword(Keyword::Flying),
            ),
        }))
}
