use crate::ids::ALL_OF_HISTORY_ALL_AT_ONCE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// All of History, All at Once: Time travel. (For each suspended card you own and each permanent you control with a time counter on it, you may add or remove a time counter.)
// Storm (When you cast this spell, copy it for each spell cast before it this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        ALL_OF_HISTORY_ALL_AT_ONCE,
        "All of History, All at Once",
        "{2}{U}{U}",
    )
    .spell(vec![], Effect::time_travel())
    .with_ability(Ability::storm())
}
