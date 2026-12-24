use crate::helpers::*;
use crate::ids::KOR_ENTANGLERS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Kor Entanglers: Rally — Whenever this creature or another Ally you control enters, tap target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KOR_ENTANGLERS,
        "Kor Entanglers",
        "{4}{W}",
        &["Kor", "Soldier", "Ally"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), another_ally_enters()]),
            vec![TargetSpec::object(opponents_creature())],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("Rally — Whenever this creature or another Ally you control enters, tap target creature an opponent controls."),
    )
}
