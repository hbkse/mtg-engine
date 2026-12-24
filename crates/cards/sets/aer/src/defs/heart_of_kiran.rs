use crate::ids::HEART_OF_KIRAN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Heart of Kiran: Flying, vigilance
// Crew 3 (Tap any number of creatures you control with total power 3 or more: This Vehicle becomes an artifact creature until end of turn.)
// You may remove a loyalty counter from a planeswalker you control rather than pay Heart of Kiran's crew cost.
pub fn card() -> CardDefinition {
    // Rule 702.122a: the crew ability, with the alternative of removing a
    // loyalty counter from a planeswalker you control in place of tapping
    // creatures (an ordinary activated ability, not a loyalty ability).
    let Ability::Activated(mut crew) = Ability::crew(3) else {
        unreachable!()
    };
    crew.costs = vec![Cost::OneOf(vec![
        Cost::Crew(3),
        Cost::remove_counters_from(
            ObjectFilter::permanent()
                .with_type(CardType::Planeswalker)
                .you_control(),
            CounterKind::Loyalty,
            1,
        ),
    ])];
    CardDefinition::artifact(HEART_OF_KIRAN, "Heart of Kiran", "{2}")
        .legendary()
        .with_subtypes(&["Vehicle"])
        .with_pt(4, 4)
        .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
        .with_ability(Ability::Activated(crew))
}
