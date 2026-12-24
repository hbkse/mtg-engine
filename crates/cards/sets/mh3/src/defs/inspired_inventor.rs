use crate::helpers::*;
use crate::ids::INSPIRED_INVENTOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Inspired Inventor: When this creature enters, choose one —
// • You get {E}{E}{E} (three energy counters).
// • Put a +1/+1 counter on target creature.
// • Create a 1/1 colorless Servo artifact creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(INSPIRED_INVENTOR, "Inspired Inventor", "{2}{W}", &["Human", "Artificer"], 2, 2)
        .with_ability(
            Ability::triggered_modal(
                Trigger::this_enters(),
                None,
                vec![
                    (vec![], Effect::energy(PlayerRef::Controller, 3)),
                    (
                        vec![TargetSpec::creature()],
                        plus_one_counter(Objects::Target(0)),
                    ),
                    (
                        vec![],
                        Effect::create_tokens(token("mh3", token_ids::SERVO), 1),
                    ),
                ],
                false,
            )
            .with_text("When this creature enters, choose one —\n• You get {E}{E}{E} (three energy counters).\n• Put a +1/+1 counter on target creature.\n• Create a 1/1 colorless Servo artifact creature token."),
        )
}
