use crate::ids::PORT_INSPECTOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Port Inspector: Whenever this creature becomes blocked, you may look at defending player's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PORT_INSPECTOR, "Port Inspector", "{1}{U}", &["Human"], 1, 2)
        .with_ability(
            // Rule 509.3c: once, however many creatures block it.
            Ability::triggered(
                Trigger::BecomesBlocked {
                    what: ObjectFilter::attached_self(),
                    each_creature: false,
                    by: None,
                },
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::look_at_hand(ControllerFilter::DefendingPlayer)),
                },
            )
            .with_text(
                "Whenever this creature becomes blocked, you may look at defending player's hand.",
            ),
        )
}
