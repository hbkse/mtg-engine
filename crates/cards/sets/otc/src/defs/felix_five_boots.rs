use crate::helpers::*;
use crate::ids::FELIX_FIVE_BOOTS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Felix Five-Boots: Menace, ward {2}
// If a creature you control dealing combat damage to a player causes a triggered ability of a permanent you control to trigger, that ability triggers an additional time.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FELIX_FIVE_BOOTS,
        "Felix Five-Boots",
        "{2}{B}{G}{U}",
        &["Ooze", "Rogue"],
        5,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Menace])
    .with_ability(Ability::ward("{2}", 0))
    // Rule 603.2d.
    .with_ability(Ability::Static(
        StaticAbility::triggers_additional_time_caused_by(
            ObjectFilter::permanent().you_control(),
            EventFilter::player_dealt_damage(Who::Any, Some(true)).source(creatures_you_control()),
        ),
    ))
}
