use crate::ids::WILDERNESS_HYPNOTIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Wilderness Hypnotist: {T}: Target red or green creature gets -2/-0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WILDERNESS_HYPNOTIST,
        "Wilderness Hypnotist",
        "{2}{U}{U}",
        &["Merfolk", "Wizard"],
        1,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .color(Color::Red)
                    .color(Color::Green),
            )],
            Effect::pump(0, -2, 0),
        )
        .with_text("{T}: Target red or green creature gets -2/-0 until end of turn."),
    )
}
