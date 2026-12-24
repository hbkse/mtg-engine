use crate::helpers::*;
use crate::ids::WINDREAVER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Windreaver: Flying
// {W}: This creature gains vigilance until end of turn.
// {W}: This creature gets +0/+1 until end of turn.
// {U}: Switch this creature's power and toughness until end of turn.
// {U}: Return this creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WINDREAVER, "Windreaver", "{3}{W}{U}", &["Elemental"], 1, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::activated(
                vec![mana("{W}")],
                vec![],
                Effect::gain_keyword(Objects::This, Keyword::Vigilance),
            )
            .with_text("{W}: This creature gains vigilance until end of turn."),
        )
        .with_ability(
            Ability::activated(vec![mana("{W}")], vec![], Effect::pump_self(0, 1))
                .with_text("{W}: This creature gets +0/+1 until end of turn."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{U}")],
                vec![],
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::SwitchPowerToughness,
                ),
            )
            .with_text("{U}: Switch this creature's power and toughness until end of turn."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{U}")],
                vec![],
                Effect::ReturnToHand(Objects::This),
            )
            .with_text("{U}: Return this creature to its owner's hand."),
        )
}
