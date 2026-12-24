use crate::ids::SURRAKAR_BANISHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Surrakar Banisher: When this creature enters, you may return target tapped creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SURRAKAR_BANISHER,
        "Surrakar Banisher",
        "{4}{U}",
        &["Surrakar"],
        3,
        3,
    )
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
