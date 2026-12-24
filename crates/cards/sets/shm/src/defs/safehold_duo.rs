use crate::ids::SAFEHOLD_DUO;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Safehold Duo: Whenever you cast a green spell, this creature gets +1/+1 until end of turn.
// Whenever you cast a white spell, this creature gains vigilance until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAFEHOLD_DUO,
        "Safehold Duo",
        "{3}{G/W}",
        &["Elf", "Warrior", "Shaman"],
        2,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().color(Color::Green)),
            vec![],
            Effect::pump_self(1, 1),
        )
        .with_text("Whenever you cast a green spell, this creature gets +1/+1 until end of turn."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().color(Color::White)),
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Vigilance),
        )
        .with_text(
            "Whenever you cast a white spell, this creature gains vigilance until end of turn.",
        ),
    )
}
