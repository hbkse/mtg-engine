use crate::ids::PIR_IMAGINATIVE_RASCAL;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Pir, Imaginative Rascal: Partner with Toothy, Imaginary Friend (When this creature enters, target player may put Toothy into their hand from their library, then shuffle.)
// If one or more counters would be put on a permanent your team controls, that many plus one of each of those kinds of counters are put on that permanent instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PIR_IMAGINATIVE_RASCAL,
        "Pir, Imaginative Rascal",
        "{2}{G}",
        &["Human"],
        1,
        1,
    )
    .legendary()
    // Rule 702.124j.
    .partner_with("Toothy, Imaginary Friend")
    // Rules 614.1a / 122.6: one more of each kind put.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::counters_put(
            ObjectFilter::permanent().you_control(),
            None,
            Who::any(),
        ),
        instead: Instead::plus(1),
    }))
}
