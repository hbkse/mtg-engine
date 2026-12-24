use crate::helpers::*;
use crate::ids::UNIFIED_WILL;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Unified Will: Counter target spell if you control more creatures than that spell's controller.
pub fn card() -> CardDefinition {
    CardDefinition::instant(UNIFIED_WILL, "Unified Will", "{1}{U}").spell(
        vec![TargetSpec::spell()],
        // Checked as it resolves (ruling).
        Effect::ForEachPlayer {
            players: PlayerRef::ControllerOfTarget(0),
            effect: Box::new(Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::Minus(
                        Box::new(count(creatures_you_control())),
                        Box::new(count(ObjectFilter::creature().controlled_by_that_player())),
                    ),
                    n: 1,
                },
                Effect::counter(0),
            )),
        },
    )
}
