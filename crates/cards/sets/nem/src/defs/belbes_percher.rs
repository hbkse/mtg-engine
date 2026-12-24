use crate::ids::BELBES_PERCHER;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Belbe's Percher: Flying
// This creature can block only creatures with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BELBES_PERCHER, "Belbe's Percher", "{2}{B}", &["Bird"], 2, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::can_block_only(
                ObjectFilter::creature().with_keyword(Keyword::Flying),
            ),
        }))
}
