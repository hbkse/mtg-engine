use crate::helpers::*;
use crate::ids::ENDLING;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Endling: {B}: This creature gains menace until end of turn.
// {B}: This creature gains deathtouch until end of turn.
// {B}: This creature gains undying until end of turn. (When this creature dies, if it had no +1/+1 counters on it, return it to the battlefield under its owner's control with a +1/+1 counter on it.)
// {1}: This creature gets +1/-1 or -1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ENDLING,
        "Endling",
        "{2}{B}{B}",
        &["Zombie", "Shapeshifter"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Menace),
        )
        .with_text("{B}: This creature gains menace until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Deathtouch),
        )
        .with_text("{B}: This creature gains deathtouch until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}")],
            vec![],
            Effect::gain_ability(Objects::This, Ability::undying()),
        )
        .with_text("{B}: This creature gains undying until end of turn. (When this creature dies, if it had no +1/+1 counters on it, return it to the battlefield under its owner's control with a +1/+1 counter on it.)"),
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
