use crate::ids::EMPYREAL_VOYAGER;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Flying, Trample},
    Trigger,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Empyreal Voyager: Flying, trample
// Whenever this creature deals combat damage to a player, you get that many {E} (energy counters).
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EMPYREAL_VOYAGER,
        "Empyreal Voyager",
        "{1}{G}{U}",
        &["Vedalken", "Scout"],
        2,
        3,
    )
    .with_keywords(&[Flying, Trample])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::energy(PlayerRef::Controller, Amount::EventAmount),
        )
        .with_text("Whenever this creature deals combat damage to a player, you get that many {E} (energy counters)."),
    )
}
