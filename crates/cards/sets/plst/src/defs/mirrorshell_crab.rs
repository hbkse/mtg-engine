use crate::helpers::*;
use crate::ids::MIRRORSHELL_CRAB;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetFilter, TargetSpec};

// Mirrorshell Crab: Ward {3} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {3}.)
// Channel — {2}{U}, Discard this card: Counter target spell or ability unless its controller pays {3}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MIRRORSHELL_CRAB,
        "Mirrorshell Crab",
        "{5}{U}{U}",
        &["Crab"],
        5,
        7,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::ward("{3}", 0))
    .with_ability(
        // Rule 113.8: "its controller" is the controller of the spell or
        // of the ability on the stack.
        Ability::activated(
            vec![Cost::Mana(cost("{2}{U}")), Cost::DiscardThis],
            vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
                TargetFilter::Object(ObjectFilter::spell()),
                TargetFilter::stack_ability(ControllerFilter::Any),
            ]))],
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: ResolutionCost::Mana {
                    mana: cost("{3}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::counter(0))),
            },
        )
        .with_text("Channel — {2}{U}, Discard this card: Counter target spell or ability unless its controller pays {3}."),
    )
}
