use crate::ids::QUICKLING;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Quickling: Flash (You may cast this spell any time you could cast an instant.)
// Flying
// When this creature enters, sacrifice it unless you return another creature you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QUICKLING,
        "Quickling",
        "{1}{U}",
        &["Faerie", "Rogue"],
        2,
        2,
    )
    .with_keywords(&[Flash, Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::seq(vec![
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::creature().you_control().other(),
                    count: Amount::Fixed(1),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }.named("chosen"),
                Effect::If {
                    condition: Condition::Matches {
                        what: Objects::named("chosen"),
                        filter: ObjectFilter::permanent(),
                    },
                    then: Box::new(Effect::ReturnToHand(Objects::named("chosen"))),
                    // The creature that entered, not a later object.
                    otherwise: Some(Box::new(Effect::sacrifice(Objects::Matching(
                        ObjectFilter::attached_self(),
                    )))),
                },
            ]),
        )
        .with_text("When this creature enters, sacrifice it unless you return another creature you control to its owner's hand."),
    )
}
