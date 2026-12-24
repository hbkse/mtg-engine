use crate::ids::TEZZERET_THE_SEEKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tezzeret the Seeker: +1: Untap up to two target artifacts.
// −X: Search your library for an artifact card with mana value X or less, put it onto the battlefield, then shuffle.
// −5: Artifacts you control become artifact creatures with base power and toughness 5/5 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        TEZZERET_THE_SEEKER,
        "Tezzeret the Seeker",
        "{3}{U}{U}",
        "Tezzeret",
        4,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )
            .up_to(Amount::Fixed(2))],
            Effect::Untap(Objects::EachTarget),
        )
        .with_text("+1: Untap up to two target artifacts."),
    )
    .with_ability(
        Ability::loyalty_minus_x(
            vec![],
            Effect::search_library(
                ObjectFilter::card_in_library()
                    .with_type(CardType::Artifact)
                    .max_mana_value_amount(Amount::X),
                1,
                CardDestination::Battlefield,
            ),
        )
        .with_text("−X: Search your library for an artifact card with mana value X or less, put it onto the battlefield, then shuffle."),
    )
    .with_ability(
        Ability::loyalty(
            -5,
            vec![],
            Effect::Continuous {
                what: Objects::Matching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control(),
                ),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    set_base_pt: Some((5, 5)),
                    ..Default::default()
                }),
                until_end_of_turn: true,
            },
        )
        .with_text("−5: Artifacts you control become artifact creatures with base power and toughness 5/5 until end of turn."),
    )
}
