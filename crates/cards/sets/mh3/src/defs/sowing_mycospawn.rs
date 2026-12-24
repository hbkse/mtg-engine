use crate::ids::SOWING_MYCOSPAWN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sowing Mycospawn: Devoid (This card has no color.)
// Kicker {1}{C} (You may pay an additional {1}{C} as you cast this spell.)
// When you cast this spell, search your library for a land card, put it onto the battlefield, then shuffle.
// When you cast this spell, if it was kicked, exile target land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOWING_MYCOSPAWN,
        "Sowing Mycospawn",
        "{3}{G}",
        &["Eldrazi", "Fungus"],
        3,
        3,
    )
    .devoid()
    .with_ability(Ability::kicker("{1}{C}"))
    .with_ability(
        Ability::triggered(
            Trigger::you_cast_this_spell(),
            vec![],
            Effect::search_library(
                ObjectFilter::card_in_library().with_type(CardType::Land),
                1,
                CardDestination::Battlefield,
            ),
        )
        .with_text("When you cast this spell, search your library for a land card, put it onto the battlefield, then shuffle."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::you_cast_this_spell(),
            Condition::Kicked,
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Land),
            )],
            Effect::exile(Objects::Target(0)),
        )
        .with_text("When you cast this spell, if it was kicked, exile target land."),
    )
}
