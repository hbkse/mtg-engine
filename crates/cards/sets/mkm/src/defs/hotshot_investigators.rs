use crate::ids::HOTSHOT_INVESTIGATORS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Hotshot Investigators: When this creature enters, return up to one other target creature to its owner's hand. If you controlled it, investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(HOTSHOT_INVESTIGATORS, "Hotshot Investigators", "{5}{U}", &["Vedalken", "Detective"], 4, 4)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(ObjectFilter::creature().other()).optional()],
                Effect::seq(vec![
                    Effect::ReturnToHand(Objects::Target(0)),
                    // Rule 608.2h: as it last existed on the battlefield.
                    Effect::when(
                        Condition::Matches {
                            what: Objects::Target(0),
                            filter: ObjectFilter::in_zone(FilterZone::Any).you_control(),
                        },
                        Effect::investigate(),
                    ),
                ]),
            )
            .with_text("When this creature enters, return up to one other target creature to its owner's hand. If you controlled it, investigate."),
        )
}
