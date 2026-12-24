use crate::ids::DEEPWATER_HYPNOTIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Deepwater Hypnotist: Inspired — Whenever this creature becomes untapped, target creature an opponent controls gets -3/-0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEEPWATER_HYPNOTIST,
        "Deepwater Hypnotist",
        "{1}{U}",
        &["Merfolk", "Wizard"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::becomes_untapped(ObjectFilter::attached_self()),
            vec![TargetSpec::creature().opponent_controls()],
            Effect::pump(0, -3, 0),
        )
        .with_text("Inspired — Whenever this creature becomes untapped, target creature an opponent controls gets -3/-0 until end of turn."),
    )
}
