use crate::ids::STOLEN_UNIFORM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Stolen Uniform: Choose target creature you control and target Equipment. Gain control of that Equipment until end of turn. Attach it to the chosen creature. When you lose control of that Equipment this turn, if it's attached to a creature you control, unattach it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(STOLEN_UNIFORM, "Stolen Uniform", "{U}").spell(
        vec![
            TargetSpec::creature().you_control(),
            TargetSpec::object(ObjectFilter::permanent().subtype("Equipment")).separate_word(),
        ],
        Effect::seq(vec![
            Effect::GainControl {
                what: Objects::Target(1),
                player: PlayerRef::Controller,
                until_end_of_turn: true,
            },
            Effect::Attach {
                what: Objects::Target(1),
                to: Objects::Target(0),
            },
            // Rules 603.7b-c, 603.10d, 701.3d.
            Effect::delayed(
                DelayedAt::LoseControl { target: 1 },
                Effect::when(
                    Condition::Matches {
                        what: Objects::Target(1),
                        filter: ObjectFilter::permanent()
                            .attached_to(ObjectFilter::creature().you_control()),
                    },
                    Effect::Unattach(Objects::Target(1)),
                ),
            )
            .this_turn(),
        ]),
    )
}
