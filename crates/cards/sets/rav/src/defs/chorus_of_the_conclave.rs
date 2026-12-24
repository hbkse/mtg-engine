use crate::ids::CHORUS_OF_THE_CONCLAVE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Chorus of the Conclave: Forestwalk (This creature can't be blocked as long as defending player controls a Forest.)
// As an additional cost to cast creature spells, you may pay any amount of mana. If you do, that creature enters with that many additional +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHORUS_OF_THE_CONCLAVE,
        "Chorus of the Conclave",
        "{4}{G}{G}{W}{W}",
        &["Dryad"],
        3,
        8,
    )
    .legendary()
    .with_keywords(&[Keyword::Forestwalk])
    // Rules 118.8 / 601.2b / 614.1c: only while it's on the battlefield, so
    // not for itself (ruling).
    .with_ability(Ability::Static(StaticAbility::OptionalManaForCounters {
        spells: ObjectFilter::spell().with_type(CardType::Creature),
        counter: CounterKind::PlusOnePlusOne,
    }))
}
