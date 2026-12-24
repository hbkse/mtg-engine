use crate::ids::BIGFIN_BOUNCER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Bigfin Bouncer: When this creature enters, return target creature an opponent controls to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BIGFIN_BOUNCER,
        "Bigfin Bouncer",
        "{3}{U}",
        &["Shark", "Pirate"],
        3,
        2,
    )
    .with_ability(Ability::triggered(
        Trigger::this_enters(),
        vec![TargetSpec::creature().opponent_controls()],
        Effect::ReturnToHand(Objects::Target(0)),
    ).with_text("When this creature enters, return target creature an opponent controls to its owner's hand."))
}
