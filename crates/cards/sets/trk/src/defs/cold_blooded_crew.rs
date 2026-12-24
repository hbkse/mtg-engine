use crate::helpers::*;
use crate::ids::COLD_BLOODED_CREW;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cold-Blooded Crew: When this creature enters, put two +1/+1 counters on target creature.
// This creature can't be blocked by creatures with power 2 or less.
// Basic landcycling {2} ({2}, Discard this card: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COLD_BLOODED_CREW,
        "Cold-Blooded Crew",
        "{4}{G}{G}",
        &["Gorn", "Warrior"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_enters(),
            vec![TargetSpec::creature()],
            put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 2),
        )
        .with_text("When this creature enters, put two +1/+1 counters on target creature."),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().max_power(2)),
    }))
    .with_ability(Ability::typecycling("Basic land", "{2}"))
}
