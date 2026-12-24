use crate::helpers::*;
use crate::ids::VIVISECTION_EVANGELIST;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Vivisection Evangelist: Vigilance
// Corrupted — When this creature enters, if an opponent has three or more poison counters, destroy target creature or planeswalker an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIVISECTION_EVANGELIST,
        "Vivisection Evangelist",
        "{3}{W}{B}",
        &["Phyrexian", "Cleric"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            corrupted(),
            vec![TargetSpec::object(creature_or_planeswalker().opponent_controls())],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("Corrupted — When this creature enters, if an opponent has three or more poison counters, destroy target creature or planeswalker an opponent controls."),
    )
}
