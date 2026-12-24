use crate::helpers::*;
use crate::ids::TURTLESHELL_CHANGELING;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::ContinuousEffectKind;

// Turtleshell Changeling: Changeling (This card is every creature type.)
// {1}{U}: Switch this creature's power and toughness until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TURTLESHELL_CHANGELING,
        "Turtleshell Changeling",
        "{3}{U}",
        &["Shapeshifter"],
        1,
        4,
    )
    .with_keywords(&[Keyword::Changeling])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{U}")],
            vec![],
            // Rule 613.4d: applied after every other power/toughness effect.
            Effect::until_end_of_turn(Objects::This, ContinuousEffectKind::SwitchPowerToughness),
        )
        .with_text("{1}{U}: Switch this creature's power and toughness until end of turn."),
    )
}
