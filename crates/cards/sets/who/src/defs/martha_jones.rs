use crate::ids::MARTHA_JONES;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Martha Jones: Woman Who Walked the Earth — When Martha Jones enters, investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// Whenever you sacrifice a Clue, Martha Jones and up to one other target creature can't be blocked this turn.
// Doctor's companion (You can have two commanders if the other is the Doctor.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(MARTHA_JONES, "Martha Jones", "{2}{U}", &["Human", "Cleric"], 3, 2)
        .legendary()
        .with_ability(
            Ability::when_enters(Effect::investigate())
                .with_text("Woman Who Walked the Earth — When Martha Jones enters, investigate."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::Sacrificed)
                        .by(Who::You)
                        .object(ObjectFilter::in_zone(FilterZone::Any).subtype("Clue")),
                ),
                vec![TargetSpec::creature().other().optional()],
                Effect::seq(vec![
                    Effect::restrict(Objects::This, Restriction::CantBeBlocked),
                    Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
                ]),
            )
            .with_text("Whenever you sacrifice a Clue, Martha Jones and up to one other target creature can't be blocked this turn."),
        )
        .with_keywords(&[Keyword::DoctorsCompanion])
}
