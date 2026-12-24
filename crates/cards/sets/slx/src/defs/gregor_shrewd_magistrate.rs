use crate::ids::GREGOR_SHREWD_MAGISTRATE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};

// Gregor, Shrewd Magistrate: Skulk (This creature can't be blocked by creatures with greater power.)
// Whenever Gregor, Shrewd Magistrate deals combat damage to a player, draw cards equal to its power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GREGOR_SHREWD_MAGISTRATE, "Gregor, Shrewd Magistrate", "{1}{W}{U}", &["Human", "Advisor"], 1, 3)
        .legendary()
        .with_ability(Ability::skulk())
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                // Rule 608.2h: its power as the ability resolves, or as it
                // last existed.
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::Quantity { of: Objects::This, what: Quantity::Power },
                },
            )
            .with_text("Whenever Gregor, Shrewd Magistrate deals combat damage to a player, draw cards equal to its power."),
        )
}
