use crate::helpers::*;
use crate::ids::REVEILLE_SQUAD;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Reveille Squad: Whenever one or more creatures attack you, if this creature is untapped, you may untap all creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(REVEILLE_SQUAD, "Reveille Squad", "{2}{W}{W}", &["Human", "Rebel"], 3, 3).with_ability(
        // Rule 603.4: an intervening "if".
        Ability::triggered_if(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::Attacked)
                    .object(ObjectFilter::creature().attacking_player(ControllerFilter::You)),
            ),
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::permanent().tapped(false),
            },
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::Untap(Objects::Matching(creatures_you_control()))),
            },
        )
        .with_text("Whenever one or more creatures attack you, if this creature is untapped, you may untap all creatures you control."),
    )
}
