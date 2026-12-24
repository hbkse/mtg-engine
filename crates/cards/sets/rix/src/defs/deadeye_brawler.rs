use crate::ids::DEADEYE_BRAWLER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Deadeye Brawler: Deathtouch
// Ascend (If you control ten or more permanents, you get the city's blessing for the rest of the game.)
// Whenever this creature deals combat damage to a player, if you have the city's blessing, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEADEYE_BRAWLER,
        "Deadeye Brawler",
        "{2}{U}{B}",
        &["Human", "Pirate"],
        2,
        4,
    )
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(Ability::ascend())
    .with_ability(
        Ability::triggered_if(
            Trigger::this_deals_combat_damage_to_player(),
            Condition::citys_blessing(),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever this creature deals combat damage to a player, if you have the city's blessing, draw a card."),
    )
}
