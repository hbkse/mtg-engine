use crate::helpers::*;
use crate::ids::STRIDEHANGAR_AUTOMATON;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Stridehangar Automaton: Thopters you control get +1/+1.
// If one or more artifact tokens would be created under your control, those tokens plus an additional 1/1 colorless Thopter artifact creature token with flying are created instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STRIDEHANGAR_AUTOMATON,
        "Stridehangar Automaton",
        "{3}",
        &["Construct"],
        1,
        4,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::anthem(
        ObjectFilter::permanent().subtype("Thopter").you_control(),
        1,
        1,
    ))
    // Rules 614.1a, 111.1.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::TokensCreated {
            by: Who::You,
            what: Some(ObjectFilter::permanent().with_type(CardType::Artifact)),
        },
        instead: Instead::AlsoCreateToken(Box::new(token("dft", token_ids::THOPTER_1_1_COLORLESS))),
    }))
}
