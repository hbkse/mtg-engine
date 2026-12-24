use crate::ids::GRAVEN_ABOMINATION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Graven Abomination: Whenever this creature attacks, exile target card from defending player's graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRAVEN_ABOMINATION,
        "Graven Abomination",
        "{3}",
        &["Horror"],
        3,
        1,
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
            "Whenever this creature attacks, exile target card from defending player's graveyard.",
        ),
    )
}
