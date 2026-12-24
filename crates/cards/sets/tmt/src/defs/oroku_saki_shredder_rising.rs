use crate::helpers::*;
use crate::ids::OROKU_SAKI_SHREDDER_RISING;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Oroku Saki, Shredder Rising: Sneak {1}{B} (You may cast this spell for {1}{B} if you also return an unblocked attacker you control to hand during the declare blockers step. He enters tapped and attacking.)
// Whenever Oroku Saki deals combat damage to a player, you draw a card and lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OROKU_SAKI_SHREDDER_RISING,
        "Oroku Saki, Shredder Rising",
        "{2}{B}",
        &["Human", "Ninja"],
        3,
        1,
    )
    .legendary()
    .with_ability(Ability::sneak("{1}{B}"))
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
        )
        .with_text(
            "Whenever Oroku Saki deals combat damage to a player, you draw a card and lose 1 life.",
        ),
    )
}
