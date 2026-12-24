use crate::helpers::*;
use crate::ids::THOPTER_SHOP;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::Predicate;

// Thopter Shop: Whenever one or more artifact creatures you control die, draw a card. This ability triggers only once each turn.
// {2}{W}, {T}: Create a 1/1 colorless Thopter artifact creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THOPTER_SHOP, "Thopter Shop", "{3}")
.with_ability(Ability::triggered_once_per_turn(
    Trigger::OneOrMore(EventFilter::dies(creatures_you_control().with(Predicate::Type(vec![CardType::Artifact])))),
    vec![],
    Effect::draw(1),
).with_text("Whenever one or more artifact creatures you control die, draw a card. This ability triggers only once each turn."))
.with_ability(Ability::activated(
    vec![mana("{2}{W}"), Cost::Tap],
    vec![],
    Effect::create_tokens(token("brc", token_ids::THOPTER_1_1_COLORLESS), 1),
).with_text("{2}{W}, {T}: Create a 1/1 colorless Thopter artifact creature token with flying."))
}
