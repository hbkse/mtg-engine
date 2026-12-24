use crate::ids::EMBERSTRIKE_DUO;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Emberstrike Duo: Whenever you cast a black spell, this creature gets +1/+1 until end of turn.
// Whenever you cast a red spell, this creature gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EMBERSTRIKE_DUO,
        "Emberstrike Duo",
        "{1}{B/R}",
        &["Elemental", "Warrior", "Shaman"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().color(Color::Black)),
            vec![],
            Effect::pump_self(1, 1),
        )
        .with_text("Whenever you cast a black spell, this creature gets +1/+1 until end of turn."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().color(Color::Red)),
            vec![],
            Effect::gain_keyword(mtg_engine_core::effect::Objects::This, Keyword::FirstStrike),
        )
        .with_text(
            "Whenever you cast a red spell, this creature gains first strike until end of turn.",
        ),
    )
}
