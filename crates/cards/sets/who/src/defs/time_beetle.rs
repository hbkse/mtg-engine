use crate::ids::TIME_BEETLE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Time Beetle: Skulk (This creature can't be blocked by creatures with greater power.)
// Parallel Universe — Whenever this creature deals combat damage to a player, time travel. (For each suspended card you own and each permanent you control with a time counter on it, you may add or remove a time counter.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(TIME_BEETLE, "Time Beetle", "{1}{U}", &["Alien", "Insect"], 1, 1)
        .with_ability(Ability::skulk())
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::time_travel(),
            )
            .with_text("Parallel Universe — Whenever this creature deals combat damage to a player, time travel."),
        )
}
