use crate::helpers::*;
use crate::ids::BATTLEFIELD_IMPROVISATION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Battlefield Improvisation: Target creature gets +2/+2 until end of turn. If that creature is attacking, you may attach any number of Equipment you control to it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        BATTLEFIELD_IMPROVISATION,
        "Battlefield Improvisation",
        "{1}{W}",
    )
    .spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 2, 2),
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::creature().attacking(),
                },
                // Rules 608.2d, 701.3a: one that can't be attached to that
                // creature stays where it is.
                Effect::seq(vec![
                    Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: ObjectFilter::permanent().subtype("Equipment").you_control(),
                        count: Amount::Fixed(i32::MAX),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: true,
                        together: vec![],
                    }
                    .named("chosen"),
                    Effect::Attach {
                        what: Objects::named("chosen"),
                        to: Objects::Target(0),
                    },
                ]),
            ),
        ]),
    )
}
