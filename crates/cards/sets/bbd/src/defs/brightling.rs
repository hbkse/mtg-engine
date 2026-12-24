use crate::helpers::mana;
use crate::ids::BRIGHTLING;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Brightling: {W}: This creature gains vigilance until end of turn.
// {W}: This creature gains lifelink until end of turn.
// {W}: Return this creature to its owner's hand.
// {1}: This creature gets +1/-1 or -1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRIGHTLING,
        "Brightling",
        "{1}{W}{W}",
        &["Shapeshifter"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Vigilance),
        )
        .with_text("{W}: This creature gains vigilance until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Lifelink),
        )
        .with_text("{W}: This creature gains lifelink until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}")],
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("{W}: Return this creature to its owner's hand."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}")],
            vec![],
            Effect::ChoiceOf(vec![Effect::pump_self(1, -1), Effect::pump_self(-1, 1)]),
        )
        .with_text("{1}: This creature gets +1/-1 or -1/+1 until end of turn."),
    )
}
