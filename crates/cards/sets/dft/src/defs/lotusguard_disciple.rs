use crate::helpers::*;
use crate::ids::LOTUSGUARD_DISCIPLE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Lotusguard Disciple: Flying
// When this creature enters, target creature or Vehicle gains lifelink and indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOTUSGUARD_DISCIPLE,
        "Lotusguard Disciple",
        "{2}{W}",
        &["Bird", "Cleric"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creature_or_vehicle())],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Target(0), Keyword::Lifelink),
                Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
            ]),
        )
        .with_text("When this creature enters, target creature or Vehicle gains lifelink and indestructible until end of turn."),
    )
}
