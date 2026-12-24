use crate::ids::SHRIEKGEIST;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Shriekgeist: Flying
// Whenever this creature deals combat damage to a player, that player mills two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHRIEKGEIST, "Shriekgeist", "{1}{U}", &["Spirit"], 1, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::Mill {
                    player: PlayerRef::Triggering,
                    count: Amount::Fixed(2),
                },
            )
            .with_text("Whenever this creature deals combat damage to a player, that player mills two cards."),
        )
}
