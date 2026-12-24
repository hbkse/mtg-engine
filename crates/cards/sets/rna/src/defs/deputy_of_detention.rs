use crate::helpers::*;
use crate::ids::DEPUTY_OF_DETENTION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ControllerFilter, TargetSpec};

// Deputy of Detention: When this creature enters, exile target nonland permanent an opponent controls and all other nonland permanents that player controls with the same name as that permanent until this creature leaves the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEPUTY_OF_DETENTION,
        "Deputy of Detention",
        "{1}{W}{U}",
        &["Vedalken", "Wizard"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(nonland_permanent().opponent_controls())],
            Effect::Exile {
                what: target_and_namesakes(
                    nonland_permanent()
                        .controlled_by(ControllerFilter::TargetPlayerOrController(0)),
                ),
                until_source_leaves: true,
            },
        )
        .with_text("When this creature enters, exile target nonland permanent an opponent controls and all other nonland permanents that player controls with the same name as that permanent until this creature leaves the battlefield."),
    )
}
