use crate::ids::RENEGADE_WHEELSMITH;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Renegade Wheelsmith: Whenever this creature becomes tapped, target creature can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RENEGADE_WHEELSMITH,
        "Renegade Wheelsmith",
        "{1}{R}{W}",
        &["Dwarf", "Pilot"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached_self()),
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::CantBlock),
        )
        .with_text("Whenever this creature becomes tapped, target creature can't block this turn."),
    )
}
