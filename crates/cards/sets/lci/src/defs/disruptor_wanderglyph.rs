use crate::ids::DISRUPTOR_WANDERGLYPH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Disruptor Wanderglyph: Whenever this creature attacks, exile target card from an opponent's graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DISRUPTOR_WANDERGLYPH,
        "Disruptor Wanderglyph",
        "{4}",
        &["Golem"],
        3,
        4,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::Opponent),
            )],
            Effect::exile(Objects::Target(0)),
        )
        .with_text(
            "Whenever this creature attacks, exile target card from an opponent's graveyard.",
        ),
    )
}
