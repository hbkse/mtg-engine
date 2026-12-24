use crate::ids::THISTLEDOWN_DUO;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Thistledown Duo: Whenever you cast a white spell, this creature gets +1/+1 until end of turn.
// Whenever you cast a blue spell, this creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THISTLEDOWN_DUO,
        "Thistledown Duo",
        "{2}{W/U}",
        &["Kithkin", "Soldier", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().color(Color::White)),
            vec![],
            Effect::pump_self(1, 1),
        )
        .with_text("Whenever you cast a white spell, this creature gets +1/+1 until end of turn."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().color(Color::Blue)),
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Flying),
        )
        .with_text("Whenever you cast a blue spell, this creature gains flying until end of turn."),
    )
}
