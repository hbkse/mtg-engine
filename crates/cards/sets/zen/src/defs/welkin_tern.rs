use crate::ids::WELKIN_TERN;
use mtg_engine_core::ability::{Ability, Keyword::*, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Welkin Tern: Flying (This creature can't be blocked except by creatures with flying or reach.)
// This creature can block only creatures with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WELKIN_TERN, "Welkin Tern", "{1}{U}", &["Bird"], 2, 1)
        .with_keywords(&[Flying])
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::can_block_only(ObjectFilter::creature().with_keyword(Flying)),
        }))
}
