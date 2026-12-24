use crate::helpers::*;
use crate::ids::HEARTFLAME_DUELIST_HEARTFLAME_SLASH;
use mtg_engine_core::ability::{Ability, Keyword::Lifelink};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Heartflame Duelist: Instant and sorcery spells you control have lifelink.
// // Heartflame Slash: Heartflame Slash deals 3 damage to any target. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HEARTFLAME_DUELIST_HEARTFLAME_SLASH,
        "Heartflame Duelist",
        "{1}{W}",
        &["Human", "Knight"],
        3,
        1,
    )
    .with_ability(Ability::grant(
        instant_or_sorcery_spell().you_control(),
        Lifelink,
    ))
    .with_adventure(
        CardDefinition::instant(
            HEARTFLAME_DUELIST_HEARTFLAME_SLASH,
            "Heartflame Slash",
            "{2}{R}",
        )
        .with_subtypes(&["Adventure"])
        .spell(vec![TargetSpec::any_target()], Effect::damage(3, 0)),
    )
}
