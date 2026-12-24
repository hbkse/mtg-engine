use crate::ids::ERAYO_SORATAMI_ASCENDANT_ERAYOS_ESSENCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Erayo, Soratami Ascendant: Flying
// Whenever the fourth spell of a turn is cast, flip Erayo.
// // Erayo's Essence: Whenever an opponent casts their first spell each turn, counter that spell.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ERAYO_SORATAMI_ASCENDANT_ERAYOS_ESSENCE,
        "Erayo, Soratami Ascendant",
        "{1}{U}",
        &["Moonfolk", "Monk"],
        1,
        1,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::Any,
                ObjectFilter::spell().with(Predicate::NthSpellThisTurn {
                    min: 4,
                    max: Some(4),
                    among: None,
                    by_anyone: true,
                }),
            ),
            vec![],
            Effect::Flip(Objects::This),
        )
        .with_text("Whenever the fourth spell of a turn is cast, flip Erayo."),
    )
    .flips_into(
        CardDefinition::enchantment(
            ERAYO_SORATAMI_ASCENDANT_ERAYOS_ESSENCE,
            "Erayo's Essence",
            "",
        )
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::casts_nth(Who::Opponent, ObjectFilter::spell(), 1),
                vec![],
                Effect::counter(Objects::Triggering),
            )
            .with_text(
                "Whenever an opponent casts their first spell each turn, counter that spell.",
            ),
        ),
    )
}
