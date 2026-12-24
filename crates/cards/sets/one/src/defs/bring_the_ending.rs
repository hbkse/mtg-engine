use crate::helpers::*;
use crate::ids::BRING_THE_ENDING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Bring the Ending: Counter target spell unless its controller pays {2}.
// Corrupted — Counter that spell instead if its controller has three or more poison counters.
pub fn card() -> CardDefinition {
    // Corrupted here asks the spell's controller (rule 122.1f), not "an
    // opponent".
    let its_controller_corrupted = Condition::AmountAtLeast {
        amount: Amount::poison_counters(PlayerRef::ControllerOfTarget(0)),
        n: 3,
    };
    CardDefinition::instant(BRING_THE_ENDING, "Bring the Ending", "{1}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::if_else(
            its_controller_corrupted,
            Effect::counter(0),
            // Rule 118.12: "unless its controller pays".
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: ResolutionCost::Mana {
                    mana: cost("{2}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::counter(0))),
            },
        ),
    )
}
