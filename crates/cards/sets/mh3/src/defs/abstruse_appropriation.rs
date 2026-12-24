use crate::ids::ABSTRUSE_APPROPRIATION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayTerms, PlayUntil};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Abstruse Appropriation: Devoid
// Exile target nonland permanent. You may cast that card for as long as it remains exiled, and you may spend colorless mana as though it were mana of any color to cast that spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        ABSTRUSE_APPROPRIATION,
        "Abstruse Appropriation",
        "{2}{W}{B}",
    )
    .devoid()
    .spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().not_type(CardType::Land),
        )],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)).named("exiled"),
            Effect::MayPlay {
                what: Objects::named("exiled"),
                choose: None,
                until: PlayUntil::WhileExiled,
                free: false,
                cast_only: true,
                terms: PlayTerms {
                    colorless_as_any_color: true,
                    ..Default::default()
                },
            },
        ]),
    )
}
