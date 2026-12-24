use crate::ids::MUCK_DRUBB;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Muck Drubb: Flash
// When this creature enters, change the target of target spell that targets only a single creature to this creature.
// Madness {2}{B} (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(MUCK_DRUBB, "Muck Drubb", "{3}{B}{B}", &["Beast"], 3, 3)
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            // Rule 115.9c: a spell that targets only a single creature.
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::spell().targets_only(ObjectFilter::creature()),
                )],
                Effect::ChangeATargetTo {
                    target: Objects::Target(0),
                    to: Objects::This,
                },
            )
            .with_text("When this creature enters, change the target of target spell that targets only a single creature to this creature."),
        )
        .with_ability(Ability::madness("{2}{B}"))
}
