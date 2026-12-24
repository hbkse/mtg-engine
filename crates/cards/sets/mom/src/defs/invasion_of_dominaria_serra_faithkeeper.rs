use crate::ids::INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::mana::Color;

// Invasion of Dominaria: (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's defeated, exile it, then cast it transformed.)
// When this Siege enters, you gain 4 life and draw a card.
// // Serra Faithkeeper: Flying, vigilance
pub fn card() -> CardDefinition {
    CardDefinition::battle(
        INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER,
        "Invasion of Dominaria",
        "{2}{W}",
        &["Siege"],
        5,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(4),
            },
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::Fixed(1),
            },
        ]))
        .with_text("When this Siege enters, you gain 4 life and draw a card."),
    )
    .with_back_face(
        CardDefinition::creature(
            INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER,
            "Serra Faithkeeper",
            "",
            &["Angel"],
            4,
            4,
        )
        .with_color_indicator(&[Color::White])
        .with_keywords(&[Flying, Vigilance]),
    )
}
