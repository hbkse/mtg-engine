use crate::ids::GREY_KNIGHT_PARAGON;
use mtg_engine_core::ability::{Ability, Keyword::Flash, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Grey Knight Paragon: Flash
// Rites of Banishment — When this creature enters, destroy target attacking creature. If that creature is a Demon, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GREY_KNIGHT_PARAGON,
        "Grey Knight Paragon",
        "{4}{W}",
        &["Astartes", "Knight"],
        4,
        4,
    )
    .with_keywords(&[Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::creature().attacking())],
            Effect::if_else(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::creature().subtype("Demon"),
                },
                Effect::exile(Objects::Target(0)),
                Effect::Destroy(Objects::Target(0)),
            ),
        )
        .with_text("Rites of Banishment — When this creature enters, destroy target attacking creature. If that creature is a Demon, exile it instead."),
    )
}
