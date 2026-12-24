use crate::helpers::*;
use crate::ids::STAFF_OF_THE_STORYTELLER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventPredicate};
use mtg_engine_core::target::FilterZone;

// Staff of the Storyteller: When this artifact enters, create a 1/1 white Spirit creature token with flying.
// Whenever you create one or more creature tokens, put a story counter on this artifact.
// {W}, {T}, Remove a story counter from this artifact: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(STAFF_OF_THE_STORYTELLER, "Staff of the Storyteller", "{1}{W}")
.with_ability(Ability::when_enters(Effect::create_tokens(token("onc", token_ids::SPIRIT_1_1_WHITE_FLYING), 1))
    .with_text("When this artifact enters, create a 1/1 white Spirit creature token with flying."))
// Rule 111.13: a copy of a permanent spell that became a token wasn't created.
.with_ability(Ability::triggered(
    Trigger::OneOrMore(
        EventFilter::enters(creatures_you_control().token(true)).without(EventPredicate::From(FilterZone::Stack)),
    ),
    vec![],
    put_counters(Objects::This, named("story"), 1),
).with_text("Whenever you create one or more creature tokens, put a story counter on this artifact."))
.with_ability(Ability::activated(
    vec![mana("{W}"), Cost::Tap, Cost::RemoveCounters { counter: named("story"), count: 1 }],
    vec![],
    Effect::draw(1),
).with_text("{W}, {T}, Remove a story counter from this artifact: Draw a card."))
}
