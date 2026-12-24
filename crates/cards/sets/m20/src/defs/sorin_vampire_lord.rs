use crate::ids::SORIN_VAMPIRE_LORD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sorin, Vampire Lord: +1: Up to one target creature gets +2/+0 until end of turn.
// −2: Sorin deals 4 damage to any target. You gain 4 life.
// −8: Until end of turn, each Vampire you control gains "{T}: Gain control of target creature."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        SORIN_VAMPIRE_LORD,
        "Sorin, Vampire Lord",
        "{4}{B}{B}",
        "Sorin",
        4,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![TargetSpec::creature().optional()],
            Effect::pump(0, 2, 0),
        )
        .with_text("+1: Up to one target creature gets +2/+0 until end of turn."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![TargetSpec::any_target()],
            Effect::seq(vec![Effect::damage(4, 0), Effect::gain_life(4)]),
        )
        .with_text("−2: Sorin deals 4 damage to any target. You gain 4 life."),
    )
    .with_ability(
        Ability::loyalty(
            -8,
            vec![],
            // Rule 611.2c: the Vampires you control as it resolves.
            Effect::gain_ability(
                Objects::Matching(ObjectFilter::permanent().subtype("Vampire").you_control()),
                Ability::activated(
                    vec![Cost::Tap],
                    vec![TargetSpec::creature()],
                    Effect::GainControl {
                        what: Objects::Target(0),
                        player: PlayerRef::Controller,
                        until_end_of_turn: false,
                    },
                )
                .with_text("{T}: Gain control of target creature."),
            ),
        )
        .with_text("−8: Until end of turn, each Vampire you control gains \"{T}: Gain control of target creature.\""),
    )
}
