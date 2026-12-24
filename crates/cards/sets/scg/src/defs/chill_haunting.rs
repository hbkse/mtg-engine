use crate::helpers::*;
use crate::ids::CHILL_HAUNTING;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Chill Haunting: As an additional cost to cast this spell, exile X creature cards from your graveyard.
// Target creature gets -X/-X until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CHILL_HAUNTING, "Chill Haunting", "{1}{B}")
        .with_ability(Ability::AdditionalCost(Cost::ExileAnyNumber {
            filter: ObjectFilter::card_in_graveyard()
                .with_type(CardType::Creature)
                .you_own(),
            together: vec![],
        }))
        .spell(vec![TargetSpec::creature()], pump_by(0, exiled(), exiled()))
}

/// -X, where X is the number of cards exiled to cast this spell (rule
/// 601.2b: X is however many the player chooses to exile).
fn exiled() -> Amount {
    Amount::Scaled(
        Box::new(Amount::Aggregate {
            over: Objects::PaidForCost,
            what: Aggregate::Count,
        }),
        -1,
    )
}
