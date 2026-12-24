use crate::ids::SPIRE_TRACER;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Spire Tracer: This creature can't be blocked except by creatures with flying or reach.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SPIRE_TRACER, "Spire Tracer", "{G}", &["Elf", "Scout"], 1, 1)
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlockedBy(
                ObjectFilter::creature()
                    .without_keyword(Keyword::Flying)
                    .without_keyword(Keyword::Reach),
            ),
        }))
}
