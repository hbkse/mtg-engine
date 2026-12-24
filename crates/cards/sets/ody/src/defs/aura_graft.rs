use crate::ids::AURA_GRAFT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Aura Graft: Gain control of target Aura that's attached to a permanent. Attach it to another permanent it can enchant.
pub fn card() -> CardDefinition {
    CardDefinition::instant(AURA_GRAFT, "Aura Graft", "{1}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent()
                .subtype("Aura")
                .attached_to_permanent(),
        )],
        Effect::seq(vec![
            Effect::GainControl {
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                until_end_of_turn: false,
            },
            // Rules 701.3a-b: chosen as it resolves, not targeted.
            Effect::choose_objects(
                PlayerRef::Controller,
                ObjectFilter::permanent().attachable_by(0),
                1,
            )
            .named("chosen"),
            Effect::Attach {
                what: Objects::Target(0),
                to: Objects::named("chosen"),
            },
        ]),
    )
}
