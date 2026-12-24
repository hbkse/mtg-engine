use crate::ids::SHRIEKMAW;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Shriekmaw: Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
// When this creature enters, destroy target nonartifact, nonblack creature.
// Evoke {1}{B} (You may cast this spell for its evoke cost. If you do, it's sacrificed when it enters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHRIEKMAW, "Shriekmaw", "{4}{B}", &["Elemental"], 3, 2)
        .with_keywords(&[Keyword::Fear])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::creature()
                        .not_type(CardType::Artifact)
                        .with(!Predicate::Color(vec![Color::Black])),
                )],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("When this creature enters, destroy target nonartifact, nonblack creature."),
        )
        .evoke("{1}{B}")
}
