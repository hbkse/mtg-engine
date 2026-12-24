use crate::helpers::*;
use crate::ids::SINUOUS_STRIKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
// {U}: This creature gets +1/-1 until end of turn.
// Eternalize—{3}{U}{U}, Discard a card. ({3}{U}{U}, Discard a card, Exile this card from your graveyard: Create a token that's a copy of it, except it's a 4/4 black Zombie Snake Warrior with no mana cost. Eternalize only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SINUOUS_STRIKER,
        "Sinuous Striker",
        "{2}{U}",
        &["Snake", "Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(vec![mana("{U}")], vec![], Effect::pump_self(1, -1))
            .with_text("{U}: This creature gets +1/-1 until end of turn."),
    )
    .with_ability(Ability::eternalize_with(
        "{3}{U}{U}",
        vec![Cost::DiscardCard],
        "{3}{U}{U}, Discard a card",
    ))
}
