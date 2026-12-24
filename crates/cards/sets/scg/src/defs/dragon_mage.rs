use crate::ids::DRAGON_MAGE;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Dragon Mage: Flying. Whenever this creature deals combat damage to a player, each player discards their hand, then draws seven cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRAGON_MAGE,
        "Dragon Mage",
        "{5}{R}{R}",
        &["Dragon", "Wizard"],
        5,
        5,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::triggered(
        Trigger::this_deals_combat_damage_to_player(),
        vec![],
        Effect::seq(vec![
            Effect::Discard {
                player: PlayerRef::EachPlayer,
                count: None,
            },
            Effect::DrawCards {
                player: PlayerRef::EachPlayer,
                count: Amount::Fixed(7),
            },
        ]),
    ).with_text("Whenever this creature deals combat damage to a player, each player discards their hand, then draws seven cards."))
}
