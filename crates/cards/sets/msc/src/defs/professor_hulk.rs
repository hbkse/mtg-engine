use crate::ids::PROFESSOR_HULK;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Professor Hulk: Trample
// Whenever Professor Hulk deals combat damage to a player, draw that many cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PROFESSOR_HULK,
        "Professor Hulk",
        "{4}{U}{U}",
        &["Gamma", "Scientist", "Hero"],
        6,
        6,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::EventAmount,
            },
        )
        .with_text(
            "Whenever Professor Hulk deals combat damage to a player, draw that many cards.",
        ),
    )
}
