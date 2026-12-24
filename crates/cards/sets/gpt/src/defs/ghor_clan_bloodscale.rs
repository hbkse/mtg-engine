use crate::helpers::*;
use crate::ids::GHOR_CLAN_BLOODSCALE;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Ghor-Clan Bloodscale: First strike
// {3}{G}: This creature gets +2/+2 until end of turn. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GHOR_CLAN_BLOODSCALE,
        "Ghor-Clan Bloodscale",
        "{3}{R}",
        &["Lizard", "Warrior"],
        2,
        1,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(Ability::Activated(ActivatedAbility {
        once_per_turn: true,
        text: Some(
            "{3}{G}: This creature gets +2/+2 until end of turn. Activate only once each turn."
                .into(),
        ),
        ..ActivatedAbility::new(
            vec![mana("{3}{G}")],
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(2),
            },
        )
    }))
}
