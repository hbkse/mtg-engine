use crate::helpers::*;
use crate::ids::ABOLETH_SPAWN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};

// Aboleth Spawn: Flash
// Ward {2}
// Probing Telepathy — Whenever a creature entering under an opponent's control causes a triggered ability of that creature to trigger, you may copy that ability. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ABOLETH_SPAWN, "Aboleth Spawn", "{2}{U}", &["Fish", "Horror"], 2, 3)
        .with_keywords(&[Keyword::Flash])
        .with_ability(Ability::ward("{2}", 0))
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::AbilityTriggered)
                        .source(opponents_creatures())
                        .with(EventPredicate::CausedBy {
                            kind: EventKind::Entered,
                            about_source: true,
                        }),
                ),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::CopyAbility { target: Objects::Triggering }),
                },
            )
            .with_text("Probing Telepathy — Whenever a creature entering under an opponent's control causes a triggered ability of that creature to trigger, you may copy that ability. You may choose new targets for the copy."),
        )
}
