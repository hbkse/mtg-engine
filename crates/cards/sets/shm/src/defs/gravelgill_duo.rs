use crate::ids::GRAVELGILL_DUO;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Gravelgill Duo: Whenever you cast a blue spell, this creature gets +1/+1 until end of turn.
// Whenever you cast a black spell, this creature gains fear until end of turn. (It can't be blocked except by artifact creatures and/or black creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRAVELGILL_DUO,
        "Gravelgill Duo",
        "{2}{U/B}",
        &["Merfolk", "Rogue", "Warrior"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().color(Color::Blue)),
            vec![],
            Effect::pump_self(1, 1),
        )
        .with_text("Whenever you cast a blue spell, this creature gets +1/+1 until end of turn."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().color(Color::Black)),
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Fear),
        )
        .with_text("Whenever you cast a black spell, this creature gains fear until end of turn. (It can't be blocked except by artifact creatures and/or black creatures.)"),
    )
}
