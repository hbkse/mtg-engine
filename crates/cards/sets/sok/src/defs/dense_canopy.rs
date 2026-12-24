use crate::ids::DENSE_CANOPY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Dense Canopy: Creatures with flying can block only creatures with flying.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DENSE_CANOPY, "Dense Canopy", "{1}{G}").with_ability(
        Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::creature().with_keyword(Keyword::Flying),
            restriction: Restriction::can_block_only(
                ObjectFilter::creature().with_keyword(Keyword::Flying),
            ),
        }),
    )
}
