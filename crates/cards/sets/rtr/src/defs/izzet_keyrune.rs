use crate::helpers::*;
use crate::ids::IZZET_KEYRUNE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Izzet Keyrune: {T}: Add {U} or {R}.
// {U}{R}: Until end of turn, this artifact becomes a 2/1 blue and red Elemental artifact creature.
// Whenever this artifact deals combat damage to a player, you may draw a card. If you do, discard a card.
pub fn card() -> CardDefinition {
    keyrune(
        IZZET_KEYRUNE,
        "Izzet Keyrune",
        [Blue, Red],
        "{U}{R}",
        ("Elemental", 2, 1),
        vec![],
        vec![],
        "{U}{R}: Until end of turn, this artifact becomes a 2/1 blue and red Elemental artifact creature.",
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            may_draw_then_discard(),
        )
        .with_text("Whenever this artifact deals combat damage to a player, you may draw a card. If you do, discard a card."),
    )
}
