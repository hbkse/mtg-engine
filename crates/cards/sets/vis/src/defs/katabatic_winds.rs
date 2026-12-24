use crate::ids::KATABATIC_WINDS;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Katabatic Winds: Phasing (This phases in or out before you untap during each of your untap steps. While it's phased out, it's treated as though it doesn't exist.)
// Creatures with flying can't attack or block, and their activated abilities with {T} in their costs can't be activated.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(KATABATIC_WINDS, "Katabatic Winds", "{2}{G}")
        .with_keywords(&[Keyword::Phasing])
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::creature().with_keyword(Keyword::Flying),
            restriction: Restriction::CantAttackOrBlock,
        }))
        .with_ability(Ability::Static(
            StaticAbility::cant_be_activated(
                ObjectFilter::creature().with_keyword(Keyword::Flying),
            )
            .only_tap_abilities(),
        ))
}
