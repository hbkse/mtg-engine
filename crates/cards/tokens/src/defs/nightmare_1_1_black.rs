use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};
use mtg_engine_core::turn::Step;

/// "At the beginning of combat on your turn, if a card was put into exile
/// this turn, put a +1/+1 counter on this token."
pub fn token() -> CardDefinition {
    creature("Nightmare", &[Color::Black], &["Nightmare"], 1, 1).with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            // A card: not a token (rule 108.2).
            Condition::happened_this_turn(
                EventFilter::new(EventKind::ZoneChange)
                    .to(FilterZone::Exile)
                    .object(ObjectFilter::in_zone(FilterZone::Any).token(false)),
            ),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("At the beginning of combat on your turn, if a card was put into exile this turn, put a +1/+1 counter on this creature."),
    )
}
