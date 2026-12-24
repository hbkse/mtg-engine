use crate::ids::LOYAL_GYRFALCON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;

// Loyal Gyrfalcon: Defender, flying
// Whenever you cast a white spell, this creature loses defender until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOYAL_GYRFALCON,
        "Loyal Gyrfalcon",
        "{3}{W}",
        &["Bird"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Defender, Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().color(Color::White)),
            vec![],
            Effect::until_end_of_turn(
                Objects::This,
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    lose_keywords: vec![Keyword::Defender],
                    ..Default::default()
                }),
            ),
        )
        .with_text(
            "Whenever you cast a white spell, this creature loses defender until end of turn.",
        ),
    )
}
