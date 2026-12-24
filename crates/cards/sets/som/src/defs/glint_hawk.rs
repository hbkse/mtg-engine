use crate::ids::GLINT_HAWK;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Glint Hawk: Flying
// When this creature enters, sacrifice it unless you return an artifact you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GLINT_HAWK, "Glint Hawk", "{W}", &["Bird"], 2, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::seq(vec![
                    Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: ObjectFilter::permanent()
                            .with_type(CardType::Artifact)
                            .you_control(),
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
            .with_text("When this creature enters, sacrifice it unless you return an artifact you control to its owner's hand."),
        )
}
