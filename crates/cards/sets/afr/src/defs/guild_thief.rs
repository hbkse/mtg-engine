use crate::helpers::*;
use crate::ids::GUILD_THIEF;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};

// Guild Thief: Whenever this creature deals combat damage to a player, put a +1/+1 counter on it.
// Cunning Action — {3}{U}: This creature can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GUILD_THIEF,
        "Guild Thief",
        "{1}{U}",
        &["Orc", "Rogue"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text(
            "Whenever this creature deals combat damage to a player, put a +1/+1 counter on it.",
        ),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{U}")],
            vec![],
            Effect::restrict(Objects::This, Restriction::CantBeBlocked),
        )
        .with_text("Cunning Action — {3}{U}: This creature can't be blocked this turn."),
    )
}
