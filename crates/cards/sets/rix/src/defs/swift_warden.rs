use crate::ids::SWIFT_WARDEN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Swift Warden: Flash
// When this creature enters, target Merfolk you control gains hexproof until end of turn. (It can't be the target of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SWIFT_WARDEN,
        "Swift Warden",
        "{1}{G}{G}",
        &["Merfolk", "Warrior"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Merfolk").you_control(),
            )],
            Effect::gain_keyword(Objects::Target(0), Keyword::Hexproof),
        )
        .with_text("When this creature enters, target Merfolk you control gains hexproof until end of turn."),
    )
}
