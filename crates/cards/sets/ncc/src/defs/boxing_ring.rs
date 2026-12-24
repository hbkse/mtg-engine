use crate::helpers::*;
use crate::ids::BOXING_RING;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::*;

// Boxing Ring: Whenever a creature you control enters, it fights up to one target creature you don't control with the same mana value.
// {T}: Create a Treasure token. Activate only if you control a creature that fought this turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BOXING_RING, "Boxing Ring", "{1}{G}")
        .with_ability(
            Ability::triggered(
                Trigger::enters(creatures_you_control()),
                vec![
                    TargetSpec::object(opponents_creature().mana_value_amount(Amount::Quantity {
                        of: Objects::Triggering,
                        what: Quantity::ManaValue,
                    }))
                    .optional(),
                ],
                Effect::Fight {
                    a: Objects::Triggering,
                    b: Objects::Target(0),
                },
            )
            .with_text("Whenever a creature you control enters, it fights up to one target creature you don't control with the same mana value."),
        )
        .with_ability(
            activated(
                vec![Cost::Tap],
                vec![],
                Effect::create_tokens(token("snc", token_ids::TREASURE), 1),
                false,
                false,
                Some(control_at_least(
                    ObjectFilter::creature()
                        .events_this_turn(EventFilter::new(EventKind::Fought), EventRole::Object),
                    1,
                )),
            )
            .with_text("{T}: Create a Treasure token. Activate only if you control a creature that fought this turn."),
        )
}
