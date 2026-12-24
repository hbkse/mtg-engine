use crate::helpers::*;
use crate::ids::FRANTIC_SCAPEGOAT;
use mtg_engine_core::ability::{Ability, Keyword::Haste, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Frantic Scapegoat: Haste
// When this creature enters, suspect it. (It has menace and can't block.)
// Whenever one or more other creatures you control enter, if this creature is suspected, you may suspect one of the other creatures. If you do, this creature is no longer suspected.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FRANTIC_SCAPEGOAT, "Frantic Scapegoat", "{R}", &["Goat"], 1, 1)
        .with_keywords(&[Haste])
        .with_ability(
            Ability::when_enters(Effect::suspect(Objects::This))
                .with_text("When this creature enters, suspect it. (It has menace and can't block.)"),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::OneOrMore(EventFilter::enters(
                    creatures_you_control().other(),
                )),
                Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::creature().suspected(true),
                },
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        // One of the creatures that entered.
                        Effect::choose_objects(
                            PlayerRef::Controller,
                            ObjectFilter::creature().among(Objects::named("them")),
                            1,
                        ).named("chosen"),
                        Effect::suspect(Objects::named("chosen")),
                        // "If you do": only once one of them is suspected
                        // (none may be left to choose, or it can't become
                        // suspected).
                        Effect::when(
                            Condition::Matches {
                                what: Objects::named("chosen"),
                                filter: ObjectFilter::creature().suspected(true),
                            },
                            Effect::Suspect {
                                what: Objects::This,
                                suspected: false,
                            },
                        ),
                    ])),
                },
            )
            .with_text("Whenever one or more other creatures you control enter, if this creature is suspected, you may suspect one of the other creatures. If you do, this creature is no longer suspected."),
        )
}
