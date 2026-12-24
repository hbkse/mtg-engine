use crate::ids::LIGHT_OF_JUDGMENT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Light of Judgment: Light of Judgment deals 6 damage to target creature. Destroy up to one Equipment attached to that creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LIGHT_OF_JUDGMENT, "Light of Judgment", "{4}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::damage(6, 0),
            // Not targeted: chosen as it resolves.
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: ObjectFilter::permanent()
                    .subtype("Equipment")
                    .attached_to(ObjectFilter::permanent().with(Predicate::IsTarget(0))),
                count: Amount::Fixed(1),
                add_to_chosen: false,
                per_type: false,
                up_to: true,
                together: vec![],
            }
            .named("chosen"),
            Effect::Destroy(Objects::named("chosen")),
        ]),
    )
}
