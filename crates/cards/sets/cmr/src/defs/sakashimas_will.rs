use crate::helpers::*;
use crate::ids::SAKASHIMAS_WILL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sakashima's Will: Choose one. If you control a commander as you cast this spell, you may choose both instead.
// • Target opponent chooses a creature they control. You gain control of it.
// • Choose a creature you control. Each other creature you control becomes a copy of that creature until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SAKASHIMAS_WILL, "Sakashima's Will", "{3}{U}")
        .modal(vec![
            (
                vec![TargetSpec::opponent()],
                Effect::seq(vec![
                    Effect::choose_objects(
                        PlayerRef::Target(0),
                        ObjectFilter::creature().controlled_by_target(0),
                        1,
                    )
                    .named("given"),
                    Effect::GainControl {
                        what: Objects::named("given"),
                        player: PlayerRef::Controller,
                        until_end_of_turn: false,
                    },
                ]),
            ),
            (
                vec![],
                // Rule 707.2: each becomes a copy of the chosen creature's
                // copiable values.
                Effect::seq(vec![
                    Effect::choose_objects(PlayerRef::Controller, creatures_you_control(), 1)
                        .named("copied"),
                    Effect::BecomeCopy {
                        what: Objects::Matching(
                            creatures_you_control().other_than(Objects::named("copied")),
                        ),
                        of: Objects::named("copied"),
                        except: Default::default(),
                        keep_this_ability: false,
                        until_end_of_turn: true,
                    },
                ]),
            ),
        ])
        // Rules 700.2d / 601.2b: "you may choose both instead", judged as
        // the modes are chosen.
        .choosing_more_if(
            control_at_least(ObjectFilter::permanent().commander(), 1),
            1,
            2,
        )
}
