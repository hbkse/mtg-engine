use crate::helpers::*;
use crate::ids::VULTURE_FEATHERED_FIEND;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};

// Vulture, Feathered Fiend: Flying
// Whenever one or more creatures you control with flying deal combat damage to a player, put a +1/+1 counter on each of those creatures and draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VULTURE_FEATHERED_FIEND, "Vulture, Feathered Fiend", "{2}{U}{U}", &["Human", "Artificer", "Villain"], 2, 4)
.legendary()
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::triggered(
    // Rules 510.2 / 603.2c: once, whose sources matching the pattern are
    // "those creatures".
    Trigger::On(
        EventFilter::new(EventKind::RecipientDealtDamage)
            .source(creatures_you_control().with_keyword(Keyword::Flying))
            .with(EventPredicate::Combat(true))
            .by(Who::Any),
    ),
    vec![],
    Effect::seq(vec![plus_one_counter_on(Objects::named("them")), Effect::draw(1)]),
).with_text("Whenever one or more creatures you control with flying deal combat damage to a player, put a +1/+1 counter on each of those creatures and draw a card."))
}
