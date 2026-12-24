use crate::helpers::*;
use crate::ids::ONE_LAST_JOB;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// One Last Job: Spree (Choose one or more additional costs.)
// + {2} — Return target creature card from your graveyard to the battlefield.
// + {1} — Return target Mount or Vehicle card from your graveyard to the battlefield.
// + {1} — Return target Aura or Equipment card from your graveyard to the battlefield attached to a creature you control.
pub fn card() -> CardDefinition {
    let put = |attached_to: Option<Objects>| Effect::PutOntoBattlefield {
        what: Objects::Target(0),
        owner_controls: false,
        under: None,
        attached_to,
        tapped: false,
        counters: vec![],
    };
    CardDefinition::sorcery(ONE_LAST_JOB, "One Last Job", "{2}{W}").spree(vec![
        (
            "{2}",
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            put(None),
        ),
        (
            "{1}",
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_control()
                    .subtype("Mount")
                    .subtype("Vehicle"),
            )],
            put(None),
        ),
        (
            "{1}",
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_control()
                    .subtype("Aura")
                    .subtype("Equipment"),
            )],
            // The creature is chosen as it resolves, not targeted, among
            // those it can legally be attached to (ruling).
            Effect::seq(vec![
                Effect::choose_objects(
                    PlayerRef::Controller,
                    ObjectFilter::creature().you_control().attachable_by(0),
                    1,
                )
                .named("chosen"),
                put(Some(Objects::named("chosen"))),
            ]),
        ),
    ])
}
