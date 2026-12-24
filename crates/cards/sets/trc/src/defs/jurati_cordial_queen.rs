use crate::helpers::*;
use crate::ids::JURATI_CORDIAL_QUEEN;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Jurati, Cordial Queen: Whenever one or more artifact creatures you control deal combat damage to a player, create a token that's a copy of target artifact token you control.
pub fn card() -> CardDefinition {
    let artifact_creatures =
        || creatures_you_control().with(Predicate::Type(vec![CardType::Artifact]));
    CardDefinition::creature(
        JURATI_CORDIAL_QUEEN,
        "Jurati, Cordial Queen",
        "{1}{W}{U}",
        &["Borg", "Scientist"],
        3,
        3,
    )
    .legendary()
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::player_dealt_damage(Who::Any, Some(true)).source(artifact_creatures()),
            ),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .token(true)
                    .you_control(),
            )],
            token_copy(Objects::Target(0), Default::default()),
        )
        .with_text("Whenever one or more artifact creatures you control deal combat damage to a player, create a token that's a copy of target artifact token you control."),
    )
}
