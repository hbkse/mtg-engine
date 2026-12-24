use crate::ids::FEAR_OF_FAILED_TESTS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Fear of Failed Tests: Whenever this creature deals combat damage to a player, draw that many cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FEAR_OF_FAILED_TESTS,
        "Fear of Failed Tests",
        "{4}{U}",
        &["Nightmare"],
        2,
        7,
    )
    .also_type(CardType::Enchantment)
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::EventAmount,
            },
        )
        .with_text("Whenever this creature deals combat damage to a player, draw that many cards."),
    )
}
