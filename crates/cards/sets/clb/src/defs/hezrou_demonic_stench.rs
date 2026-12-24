use crate::ids::HEZROU_DEMONIC_STENCH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{EventRole, ObjectFilter};

// Hezrou: Whenever one or more creatures you control become blocked, each blocking creature gets -1/-1 until end of turn.
// // Demonic Stench: Each creature that blocked this turn gets -1/-1 until end of turn. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(HEZROU_DEMONIC_STENCH, "Hezrou", "{5}{B}{B}", &["Frog", "Demon"], 6, 6)
// Rule 509.3c.
.with_ability(Ability::triggered(
    Trigger::OneOrMore(EventFilter::new(EventKind::Blocks).with(
        EventPredicate::BecameBlocked(ObjectFilter::creature().you_control()),
    )),
    vec![],
    Effect::pump(Objects::Matching(ObjectFilter::creature().is_blocking()), -1, -1),
).with_text("Whenever one or more creatures you control become blocked, each blocking creature gets -1/-1 until end of turn."))
.with_adventure(CardDefinition::instant(HEZROU_DEMONIC_STENCH, "Demonic Stench", "{B}")
    .with_subtypes(&["Adventure"])
    .spell(vec![], Effect::pump(Objects::Matching(
        ObjectFilter::creature().events_this_turn(EventFilter::new(EventKind::Blocks), EventRole::Object)), -1, -1)))
}
