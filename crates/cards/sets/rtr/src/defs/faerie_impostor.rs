use crate::ids::FAERIE_IMPOSTOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Faerie Impostor: Flying
// When this creature enters, sacrifice it unless you return another creature you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FAERIE_IMPOSTOR, "Faerie Impostor", "{U}", &["Faerie", "Rogue"], 2, 1)
        .with_keywords(&[Keyword::Flying])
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
