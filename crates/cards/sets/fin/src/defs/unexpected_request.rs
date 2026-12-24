use crate::ids::UNEXPECTED_REQUEST;
use mtg_engine_core::ability::Keyword::Haste;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Unexpected Request: Gain control of target creature until end of turn. Untap that creature. It gains haste until end of turn. You may attach an Equipment you control to that creature. If you do, unattach it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(UNEXPECTED_REQUEST, "Unexpected Request", "{2}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::GainControl {
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                until_end_of_turn: true,
            },
            Effect::Untap(Objects::Target(0)),
            Effect::gain_keyword(Objects::Target(0), Haste),
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: ObjectFilter::permanent().subtype("Equipment").you_control(),
                count: Amount::Fixed(1),
                add_to_chosen: false,
                per_type: false,
                up_to: true,
                together: vec![],
            }
            .named("chosen"),
            Effect::Attach {
                what: Objects::named("chosen"),
                to: Objects::Target(0),
            }
            .named("attached"),
            // "If you do": it became attached. Rules 603.7c, 701.3d.
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::named("attached"),
                    n: 1,
                },
                Effect::delayed(
                    DelayedAt::NextEndStep,
                    Effect::Unattach(Objects::named("chosen")),
                ),
            ),
        ]),
    )
}
