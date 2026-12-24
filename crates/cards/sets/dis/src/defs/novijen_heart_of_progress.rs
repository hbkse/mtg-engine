use crate::helpers::*;
use crate::ids::NOVIJEN_HEART_OF_PROGRESS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Novijen, Heart of Progress: {T}: Add {C}.
// {G}{U}, {T}: Put a +1/+1 counter on each creature that entered this turn.
pub fn card() -> CardDefinition {
    CardDefinition::land(NOVIJEN_HEART_OF_PROGRESS, "Novijen, Heart of Progress")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{G}{U}"), Cost::Tap],
                vec![],
                put_counters(
                    Objects::Matching(ObjectFilter::creature().entered_zone_this_turn()),
                    CounterKind::PlusOnePlusOne,
                    1,
                ),
            )
            .with_text("{G}{U}, {T}: Put a +1/+1 counter on each creature that entered this turn."),
        )
}
