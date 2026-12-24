use crate::ids::THE_TWELFTH_DOCTOR;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate};

// The Twelfth Doctor: The first spell you cast from anywhere other than your hand each turn has demonstrate. (When you cast that spell, you may copy it. If you do, choose an opponent to also copy it. A copy of a permanent spell becomes a token.)
// Whenever you copy a spell, put a +1/+1 counter on The Twelfth Doctor.
pub fn card() -> CardDefinition {
    let from_elsewhere = ObjectFilter::spell().with(Predicate::Not(Box::new(Predicate::CastFrom(
        FilterZone::Hand,
    ))));
    CardDefinition::creature(
        THE_TWELFTH_DOCTOR,
        "The Twelfth Doctor",
        "{3}{U}{R}",
        &["Time Lord", "Doctor"],
        4,
        4,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
        spells: ObjectFilter::spell().nth_among_spells_this_turn(1, from_elsewhere),
        ability: Box::new(Ability::demonstrate()),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::copies(Who::You, ObjectFilter::spell()),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever you copy a spell, put a +1/+1 counter on The Twelfth Doctor."),
    )
}
