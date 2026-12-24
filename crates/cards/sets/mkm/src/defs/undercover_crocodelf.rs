use crate::ids::UNDERCOVER_CROCODELF;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Undercover Crocodelf: Whenever this creature deals combat damage to a player, investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// Disguise {3}{G/U}{G/U} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn it face up any time for its disguise cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNDERCOVER_CROCODELF,
        "Undercover Crocodelf",
        "{4}{G}{U}",
        &["Elf", "Crocodile", "Detective"],
        5,
        5,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::investigate(),
        )
        .with_text("Whenever this creature deals combat damage to a player, investigate."),
    )
    .with_ability(Ability::disguise("{3}{G/U}{G/U}"))
}
