use crate::ids::GREAT_OAK_GUARDIAN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Great Oak Guardian: Flash (You may cast this spell any time you could cast an instant.)
// Reach
// When this creature enters, creatures target player controls get +2/+2 until end of turn. Untap them.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GREAT_OAK_GUARDIAN, "Great Oak Guardian", "{5}{G}", &["Treefolk"], 4, 5)
        .with_keywords(&[Keyword::Flash, Keyword::Reach])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::player()],
                Effect::seq(vec![
                    Effect::call(
                        "them",
                        Objects::Matching(ObjectFilter::creature().controlled_by_target(0)),
                    ),
                    Effect::pump(Objects::named("them"), 2, 2),
                    Effect::Untap(Objects::named("them")),
                ]),
            )
            .with_text("When this creature enters, creatures target player controls get +2/+2 until end of turn. Untap them."),
        )
}
