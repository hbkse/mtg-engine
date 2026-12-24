use crate::ids::MOONSNARE_SPECIALIST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Moonsnare Specialist: Ninjutsu {2}{U} ({2}{U}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)
// When this creature enters, return up to one target creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOONSNARE_SPECIALIST,
        "Moonsnare Specialist",
        "{3}{U}",
        &["Human", "Ninja"],
        2,
        2,
    )
    .with_ability(Ability::ninjutsu("{2}{U}"))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().optional()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text(
            "When this creature enters, return up to one target creature to its owner's hand.",
        ),
    )
}
