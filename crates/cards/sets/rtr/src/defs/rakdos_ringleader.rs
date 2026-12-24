use crate::helpers::*;
use crate::ids::RAKDOS_RINGLEADER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};

// Rakdos Ringleader: First strike
// Whenever this creature deals combat damage to a player, that player discards a card at random.
// {B}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAKDOS_RINGLEADER,
        "Rakdos Ringleader",
        "{4}{B}{R}",
        &["Skeleton", "Warrior"],
        3,
        1,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::DiscardAtRandom {
                player: PlayerRef::Triggering,
                count: Amount::Fixed(1),
            },
        )
        .with_text("Whenever this creature deals combat damage to a player, that player discards a card at random."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}")],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("{B}: Regenerate this creature."),
    )
}
