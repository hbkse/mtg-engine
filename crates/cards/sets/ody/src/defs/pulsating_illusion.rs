use crate::ids::PULSATING_ILLUSION;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Pulsating Illusion: Flying
// Discard a card: This creature gets +4/+4 until end of turn. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PULSATING_ILLUSION, "Pulsating Illusion", "{4}{U}", &["Illusion"], 0, 1)
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::activated(vec![Cost::DiscardCard], vec![], Effect::pump_self(4, 4)).activate_only_once_each_turn().with_text("Discard a card: This creature gets +4/+4 until end of turn. Activate only once each turn."))
}
