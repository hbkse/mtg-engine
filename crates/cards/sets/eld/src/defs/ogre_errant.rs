use crate::ids::OGRE_ERRANT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ogre Errant: Whenever this creature attacks, another target attacking Knight gains menace until end of turn. (It can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(OGRE_ERRANT, "Ogre Errant", "{3}{R}", &["Ogre", "Knight"], 3, 4)
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .subtype("Knight")
                        .attacking()
                        .other(),
                )],
                Effect::gain_keyword(Objects::Target(0), Keyword::Menace),
            )
            .with_text("Whenever this creature attacks, another target attacking Knight gains menace until end of turn. (It can't be blocked except by two or more creatures.)"),
        )
}
