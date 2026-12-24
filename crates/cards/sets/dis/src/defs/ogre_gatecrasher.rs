use crate::ids::OGRE_GATECRASHER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ogre Gatecrasher: When this creature enters, destroy target creature with defender.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OGRE_GATECRASHER,
        "Ogre Gatecrasher",
        "{3}{R}",
        &["Ogre", "Rogue"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::creature().with_keyword(Keyword::Defender),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this creature enters, destroy target creature with defender."),
    )
}
