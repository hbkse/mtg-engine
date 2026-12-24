use crate::ids::TALARAS_BATTALION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Talara's Battalion: Cast this spell only if you've cast another green spell this turn.
// Trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TALARAS_BATTALION,
        "Talara's Battalion",
        "{1}{G}",
        &["Elf", "Warrior"],
        4,
        3,
    )
    // Rule 601.3: checked as it's cast, before this spell counts.
    .with_ability(Ability::CastOnly(Condition::AmountAtLeast {
        amount: Amount::spells_cast_this_turn(ObjectFilter::spell().color(Color::Green)),
        n: 1,
    }))
    .with_keywords(&[Keyword::Trample])
}
