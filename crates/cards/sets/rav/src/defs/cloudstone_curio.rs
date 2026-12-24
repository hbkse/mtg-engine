use crate::ids::CLOUDSTONE_CURIO;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Cloudstone Curio: Whenever a nonartifact permanent you control enters, you may return another permanent you control that shares a permanent type with it to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CLOUDSTONE_CURIO, "Cloudstone Curio", "{3}").with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .you_control()
                    .not_type(CardType::Artifact),
            ),
            vec![],
            Effect::seq(vec![
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::permanent()
                        .you_control()
                        .other_than(Objects::Triggering)
                        .shares(
                            SharedQuality::PermanentType,
                            ObjectFilter::permanent().with(Predicate::Is(Objects::Triggering)),
                        ),
                    count: Amount::Fixed(1),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }.named("chosen"),
                Effect::ReturnToHand(Objects::named("chosen")),
            ]),
        )
        .with_text("Whenever a nonartifact permanent you control enters, you may return another permanent you control that shares a permanent type with it to its owner's hand."),
    )
}
