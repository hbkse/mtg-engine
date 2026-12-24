use crate::ids::SPELLWEAVER_DUO;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spellweaver Duo: Assist (Another player can pay up to {6} of this spell's cost.)
// When this creature enters, you may return target tapped creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPELLWEAVER_DUO,
        "Spellweaver Duo",
        "{6}{U}",
        &["Human", "Wizard"],
        4,
        4,
    )
    .with_ability(Ability::assist())
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::creature().tapped(true))],
            Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
            },
        )
        .with_text(
            "When this creature enters, you may return target tapped creature to its owner's hand.",
        ),
    )
}
