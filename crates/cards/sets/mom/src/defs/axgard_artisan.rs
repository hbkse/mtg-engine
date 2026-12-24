use crate::helpers::*;
use crate::ids::AXGARD_ARTISAN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Axgard Artisan: Whenever one or more +1/+1 counters are put on this creature for the first time each turn, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AXGARD_ARTISAN,
        "Axgard Artisan",
        "{1}{R}",
        &["Dwarf", "Artificer"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::CountersPut)
                    .object(ObjectFilter::attached_self())
                    .with(EventPredicate::Counter(CounterKind::PlusOnePlusOne))
                    .with(EventPredicate::NthAboutObject(1)),
            ),
            vec![],
            Effect::create_tokens(token("mom", token_ids::TREASURE), 1),
        )
        .with_text("Whenever one or more +1/+1 counters are put on this creature for the first time each turn, create a Treasure token."),
    )
}
