use crate::ids::SILHANA_LEDGEWALKER;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Silhana Ledgewalker: Hexproof (This creature can't be the target of spells or abilities your opponents control.)
// This creature can't be blocked except by creatures with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SILHANA_LEDGEWALKER,
        "Silhana Ledgewalker",
        "{1}{G}",
        &["Elf", "Rogue"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Hexproof])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(
            ObjectFilter::creature().without_keyword(Keyword::Flying),
        ),
    }))
}
