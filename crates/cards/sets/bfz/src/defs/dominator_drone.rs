use crate::helpers::*;
use crate::ids::DOMINATOR_DRONE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Dominator Drone: Devoid (This card has no color.)
// Ingest (Whenever this creature deals combat damage to a player, that player exiles the top card of their library.)
// When this creature enters, if you control another colorless creature, each opponent loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DOMINATOR_DRONE, "Dominator Drone", "{2}{B}", &["Eldrazi", "Drone"], 3, 2)
        .devoid()
        .with_ability(Ability::ingest())
        // Rule 603.4: an intervening "if".
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                control_at_least(ObjectFilter::creature().colorless().other(), 1),
                vec![],
                Effect::LoseLife {
                    player: PlayerRef::EachOpponent,
                    amount: Amount::Fixed(2),
                },
            )
            .with_text("When this creature enters, if you control another colorless creature, each opponent loses 2 life."),
        )
}
