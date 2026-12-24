use crate::helpers::*;
use crate::ids::DREAD_CACODEMON;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};

// Dread Cacodemon: When this creature enters, if you cast it from your hand, destroy all creatures your opponents control, then tap all other creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DREAD_CACODEMON, "Dread Cacodemon", "{7}{B}{B}{B}", &["Demon"], 8, 8).with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::CastFromHand,
            vec![],
            Effect::seq(vec![
                Effect::Destroy(Objects::Matching(opponents_creatures())),
                Effect::Tap(Objects::Matching(creatures_you_control().other())),
            ]),
        )
        .with_text("When this creature enters, if you cast it from your hand, destroy all creatures your opponents control, then tap all other creatures you control."),
    )
}
