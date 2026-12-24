use crate::ids::NEUROK_COMMANDO;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Neurok Commando: Shroud (This creature can't be the target of spells or abilities.)
// Whenever this creature deals combat damage to a player, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NEUROK_COMMANDO,
        "Neurok Commando",
        "{1}{U}{U}",
        &["Human", "Rogue"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Shroud])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(1)),
            },
        )
        .with_text("Whenever this creature deals combat damage to a player, you may draw a card."),
    )
}
