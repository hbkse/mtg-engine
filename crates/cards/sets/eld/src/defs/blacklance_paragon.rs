use crate::ids::BLACKLANCE_PARAGON;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Blacklance Paragon: Flash
// When this creature enters, target Knight gains deathtouch and lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLACKLANCE_PARAGON,
        "Blacklance Paragon",
        "{1}{B}",
        &["Human", "Knight"],
        3,
        1,
    )
    .with_keywords(&[Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Knight"),
            )],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Target(0), Deathtouch),
                Effect::gain_keyword(Objects::Target(0), Lifelink),
            ]),
        )
        .with_text("When this creature enters, target Knight gains deathtouch and lifelink until end of turn."),
    )
}
