use crate::ids::EPIC_FIGHT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Epic Fight: Choose one or both —
// • Double target creature's power and toughness until end of turn.
// • Target creature you control fights target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EPIC_FIGHT, "Epic Fight", "{2}{G}")
        // Rule 700.2d: "choose one or both".
        .modal_choose(
            2,
            false,
            vec![
                (
                    vec![TargetSpec::creature()],
                    // Doubling is getting +X/+Y where X and Y are its power
                    // and toughness (rules 701.10b-c).
                    Effect::double_power_toughness(Objects::Target(0)),
                ),
                (
                    vec![
                        TargetSpec::creature().you_control(),
                        TargetSpec::creature().opponent_controls(),
                    ],
                    Effect::Fight {
                        a: Objects::Target(0),
                        b: Objects::Target(1),
                    },
                ),
            ],
        )
        .choosing_at_least(1)
}
