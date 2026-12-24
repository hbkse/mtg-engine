use crate::helpers::*;
use crate::ids::MUTANT_SURVEYOR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Mutant Surveyor: Start your engines! (If you have no speed, it starts at 1. It increases once on each of your turns when an opponent loses life. Max speed is 4.)
// {2}: This creature gets +1/+1 until end of turn.
// Max speed — {3}, Exile this card from your graveyard: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MUTANT_SURVEYOR,
        "Mutant Surveyor",
        "{2}{B}",
        &["Mutant", "Scout"],
        2,
        3,
    )
    .with_ability(Ability::start_your_engines())
    .with_ability(
        Ability::activated(vec![mana("{2}")], vec![], Effect::pump_self(1, 1))
            .with_text("{2}: This creature gets +1/+1 until end of turn."),
    )
    .with_ability(Ability::max_speed(graveyard_ability(
        vec![mana("{3}"), Cost::ExileThis],
        Effect::draw(1),
        None,
        "Max speed — {3}, Exile this card from your graveyard: Draw a card.",
    )))
}
