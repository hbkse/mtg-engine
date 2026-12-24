use crate::helpers::*;
use crate::ids::AETHER_CHANNELER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Aether Channeler: When this creature enters, choose one —
// • Create a 1/1 white Bird creature token with flying.
// • Return another target nonland permanent to its owner's hand.
// • Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AETHER_CHANNELER,
        "Aether Channeler",
        "{2}{U}",
        &["Human", "Wizard"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (
                    vec![],
                    Effect::create_tokens(token("dmu", token_ids::BIRD_1_1_WHITE), 1),
                ),
                (
                    vec![TargetSpec::object(nonland_permanent().other())],
                    Effect::ReturnToHand(Objects::Target(0)),
                ),
                (vec![], Effect::draw(1)),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —\n• Create a 1/1 white Bird creature token with flying.\n• Return another target nonland permanent to its owner's hand.\n• Draw a card."),
    )
}
