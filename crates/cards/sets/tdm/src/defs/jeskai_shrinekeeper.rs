use crate::ids::JESKAI_SHRINEKEEPER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Jeskai Shrinekeeper: Flying, haste
// Whenever this creature deals combat damage to a player, you gain 1 life and draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JESKAI_SHRINEKEEPER,
        "Jeskai Shrinekeeper",
        "{2}{U}{R}{W}",
        &["Dragon"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![Effect::gain_life(1), Effect::draw(1)]),
        )
        .with_text(
            "Whenever this creature deals combat damage to a player, you gain 1 life and draw a card.",
        ),
    )
}
