use crate::helpers::*;
use crate::ids::WOLFSBANE_HIGHLAND_HERO;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Wolfsbane, Highland Hero: Trample (This creature can deal excess combat damage to the player she's attacking.)
// {2}{G}: Wolfsbane gets +2/+2 until end of turn. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WOLFSBANE_HIGHLAND_HERO,
        "Wolfsbane, Highland Hero",
        "{1}{G}",
        &["Mutant", "Werewolf", "Hero"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::activated_once_per_turn(vec![mana("{2}{G}")], vec![], Effect::pump_self(2, 2))
            .with_text(
                "{2}{G}: Wolfsbane gets +2/+2 until end of turn. Activate only once each turn.",
            ),
    )
}
