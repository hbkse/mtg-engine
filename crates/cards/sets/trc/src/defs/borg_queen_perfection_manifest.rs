use crate::helpers::*;
use crate::ids::BORG_QUEEN_PERFECTION_MANIFEST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, Predicate, TargetSpec};

// Borg Queen, Perfection Manifest: Artifact creatures you control get +2/+0.
// When Borg Queen enters, assimilate target creature card from an opponent's graveyard. (Put it onto the battlefield under your control with a +1/+1 counter. It's a Borg artifact creature and loses all other creature types.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BORG_QUEEN_PERFECTION_MANIFEST,
        "Borg Queen, Perfection Manifest",
        "{4}{B}{B}",
        &["Borg", "Noble"],
        1,
        4,
    )
    .legendary()
    .also_type(CardType::Artifact)
    // Itself too: it's an artifact creature.
    .with_ability(Ability::anthem(
        creatures_you_control().with(Predicate::Type(vec![CardType::Artifact])),
        2,
        0,
    ))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Creature)
                    .owned_by(ControllerFilter::Opponent),
            )],
            // Rule 701.72b.
            Effect::assimilate_card(Objects::Target(0)),
        )
        .with_text(
            "When Borg Queen enters, assimilate target creature card from an opponent's graveyard.",
        ),
    )
}
