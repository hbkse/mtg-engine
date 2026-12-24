use crate::ids::HUMAN_FRAILTY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Human Frailty: Destroy target Human creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HUMAN_FRAILTY, "Human Frailty", "{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().subtype("Human"),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
