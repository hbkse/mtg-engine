use crate::helpers::*;
use crate::ids::SPELLRUNE_PAINTER_SPELLRUNE_HOWLER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;

// Spellrune Painter: Whenever you cast an instant or sorcery spell, this creature gets +1/+1 until end of turn.
// Daybound (If a player casts no spells during their own turn, it becomes night next turn.)
// // Spellrune Howler: Whenever you cast an instant or sorcery spell, this creature gets +2/+2 until end of turn.
// Nightbound (If a player casts at least two spells during their own turn, it becomes day next turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPELLRUNE_PAINTER_SPELLRUNE_HOWLER,
        "Spellrune Painter",
        "{2}{R}",
        &["Human", "Shaman", "Werewolf"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            you_cast_instant_or_sorcery(),
            vec![],
            Effect::pump_self(1, 1),
        )
        .with_text("Whenever you cast an instant or sorcery spell, this creature gets +1/+1 until end of turn."),
    )
    .with_ability(Ability::daybound())
    .with_back_face(
        CardDefinition::creature(
            SPELLRUNE_PAINTER_SPELLRUNE_HOWLER,
            "Spellrune Howler",
            "",
            &["Werewolf"],
            3,
            4,
        )
        .with_color_indicator(&[Color::Red])
        .with_ability(
            Ability::triggered(
                you_cast_instant_or_sorcery(),
                vec![],
                Effect::pump_self(2, 2),
            )
            .with_text("Whenever you cast an instant or sorcery spell, this creature gets +2/+2 until end of turn."),
        )
        .with_ability(Ability::nightbound()),
    )
}
