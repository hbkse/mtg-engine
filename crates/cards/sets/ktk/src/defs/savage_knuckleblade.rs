use crate::helpers::*;
use crate::ids::SAVAGE_KNUCKLEBLADE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Savage Knuckleblade: {2}{G}: This creature gets +2/+2 until end of turn. Activate only once each turn.
// {2}{U}: Return this creature to its owner's hand.
// {R}: This creature gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAVAGE_KNUCKLEBLADE,
        "Savage Knuckleblade",
        "{G}{U}{R}",
        &["Ogre", "Warrior"],
        4,
        4,
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            once_per_turn: true,
            ..ActivatedAbility::new(vec![mana("{2}{G}")], vec![], Effect::pump_self(2, 2))
        })
        .with_text(
            "{2}{G}: This creature gets +2/+2 until end of turn. Activate only once each turn.",
        ),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{U}")],
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("{2}{U}: Return this creature to its owner's hand."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Haste),
        )
        .with_text("{R}: This creature gains haste until end of turn."),
    )
}
