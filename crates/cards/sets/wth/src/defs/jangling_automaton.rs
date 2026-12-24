use crate::ids::JANGLING_AUTOMATON;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Jangling Automaton: Whenever this creature attacks, untap all creatures defending player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JANGLING_AUTOMATON,
        "Jangling Automaton",
        "{3}",
        &["Construct"],
        3,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::Untap(Objects::Matching(
                ObjectFilter::creature().controlled_by(ControllerFilter::DefendingPlayer),
            )),
        )
        .with_text(
            "Whenever this creature attacks, untap all creatures defending player controls.",
        ),
    )
}
