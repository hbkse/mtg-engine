use crate::helpers::*;
use crate::ids::BATTLE_HYMN;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;

// Battle Hymn: Add {R} for each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BATTLE_HYMN, "Battle Hymn", "{1}{R}").spell(
        vec![],
        Effect::produce(ManaProduce::ChoiceCounted {
            options: vec![ManaType::Red],
            count: count(creatures_you_control()),
        }),
    )
}
