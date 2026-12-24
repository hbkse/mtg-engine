use crate::helpers::*;
use crate::ids::AEGIS_AUTOMATON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Aegis Automaton: {4}{W}: Return another target creature you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AEGIS_AUTOMATON,
        "Aegis Automaton",
        "{2}",
        &["Construct"],
        0,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![mana("{4}{W}")],
            vec![TargetSpec::object(
                ObjectFilter::creature().you_control().other(),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("{4}{W}: Return another target creature you control to its owner's hand."),
    )
}
