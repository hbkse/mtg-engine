use crate::ids::EYE_COLLECTOR;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Eye Collector: Flying
// Whenever this creature deals combat damage to a player, each player mills a card. (Each player puts the top card of their library into their graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(EYE_COLLECTOR, "Eye Collector", "{B}", &["Faerie"], 1, 1)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::Mill {
                    player: PlayerRef::EachPlayer,
                    count: Amount::Fixed(1),
                },
            )
            .with_text(
                "Whenever this creature deals combat damage to a player, each player mills a card.",
            ),
        )
}
