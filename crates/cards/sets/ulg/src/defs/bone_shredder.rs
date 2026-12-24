use crate::ids::BONE_SHREDDER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bone Shredder: Flying
// Echo {2}{B} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
// When this creature enters, destroy target nonartifact, nonblack creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BONE_SHREDDER,
        "Bone Shredder",
        "{2}{B}",
        &["Phyrexian", "Minion"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::echo("{2}{B}"))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .not_type(CardType::Artifact)
                    .not_color(Color::Black),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this creature enters, destroy target nonartifact, nonblack creature."),
    )
}
