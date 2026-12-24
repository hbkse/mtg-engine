use crate::helpers::*;
use crate::ids::HOWLERS_HEAVY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Howler's Heavy: Cycling {1}{U} ({1}{U}, Discard this card: Draw a card.)
// When you cycle this card, target creature or Vehicle an opponent controls gets -3/-0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOWLERS_HEAVY,
        "Howler's Heavy",
        "{3}{U}",
        &["Seal", "Pirate"],
        3,
        4,
    )
    .with_ability(Ability::cycling("{1}{U}"))
    .with_ability(
        Ability::triggered(
            Trigger::CycleThis,
            vec![TargetSpec::object(
                creature_or_vehicle().opponent_controls(),
            )],
            Effect::pump(0, -3, 0),
        )
        .with_text("When you cycle this card, target creature or Vehicle an opponent controls gets -3/-0 until end of turn."),
    )
}
