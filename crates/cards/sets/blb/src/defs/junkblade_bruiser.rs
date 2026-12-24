use crate::ids::JUNKBLADE_BRUISER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Junkblade Bruiser: Trample
// Whenever you expend 4, this creature gets +2/+1 until end of turn. (You expend 4 as you spend your fourth total mana to cast spells during a turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JUNKBLADE_BRUISER,
        "Junkblade Bruiser",
        "{3}{R/G}{R/G}",
        &["Raccoon", "Berserker"],
        4,
        5,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::expend(Who::You, 4),
            vec![],
            Effect::pump_self(2, 1),
        )
        .with_text("Whenever you expend 4, this creature gets +2/+1 until end of turn."),
    )
}
