use crate::helpers::*;
use crate::ids::SPHINX_SOVEREIGN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Sphinx Sovereign: Flying
// At the beginning of your end step, you gain 3 life if this creature is untapped. Otherwise, each opponent loses 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPHINX_SOVEREIGN,
        "Sphinx Sovereign",
        "{4}{W}{U}{U}{B}",
        &["Sphinx"],
        6,
        6,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::if_else(
                Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::permanent().tapped(false),
                },
                Effect::gain_life(3),
                lose(3, PlayerRef::EachOpponent),
            ),
        )
        .with_text("At the beginning of your end step, you gain 3 life if this creature is untapped. Otherwise, each opponent loses 3 life."),
    )
}
