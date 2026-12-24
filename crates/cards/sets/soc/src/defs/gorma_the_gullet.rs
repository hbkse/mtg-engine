use crate::helpers::*;
use crate::ids::GORMA_THE_GULLET;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::object::CounterKind;

// Gorma, the Gullet: Lifelink
// Whenever another creature you control dies, put a +1/+1 counter on Gorma.
// Nontoken creatures you control enter with an additional +1/+1 counter on them for each creature that died under your control this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GORMA_THE_GULLET,
        "Gorma, the Gullet",
        "{1}{B}{G}",
        &["Pest", "Frog"],
        1,
        1,
    )
    .legendary()
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::dies(creatures_you_control().other()),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever another creature you control dies, put a +1/+1 counter on Gorma."),
    )
    // Rule 614.12: not Gorma itself, nor what enters with it.
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: creatures_you_control().token(false),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::count_this_turn(EventFilter::dies(creatures_you_control())),
        condition: None,
    }))
}
