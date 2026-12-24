use crate::helpers::*;
use crate::ids::KAMI_OF_CELEBRATION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayUntil;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Kami of Celebration: Whenever a modified creature you control attacks, exile the top card of your library. You may play that card this turn. (Equipment, Auras you control, and counters are modifications.)
// Whenever you cast a spell from exile, put a +1/+1 counter on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KAMI_OF_CELEBRATION,
        "Kami of Celebration", "{4}{R}", &["Spirit"], 3, 3)
    .with_ability(
        Ability::triggered(
            Trigger::attacks(creatures_you_control().modified(true)),
            vec![],
            may_play_top(1, None, PlayUntil::EndOfTurn),
        )
        .with_text("Whenever a modified creature you control attacks, exile the top card of your library. You may play that card this turn."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().cast_from(FilterZone::Exile)),
            vec![TargetSpec::creature().you_control()],
            plus_counter(0),
        )
        .with_text("Whenever you cast a spell from exile, put a +1/+1 counter on target creature you control."),
    )
}
