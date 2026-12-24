use crate::helpers::*;
use crate::ids::SPIN_ENGINE;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spin Engine: {R}: Target creature can't block this creature this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SPIN_ENGINE, "Spin Engine", "{3}", &["Construct"], 3, 1)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![mana("{R}")],
                vec![TargetSpec::creature()],
                Effect::restrict(
                    Objects::Target(0),
                    Restriction::CantBlockCreatures(ObjectFilter::attached_self()),
                ),
            )
            .with_text("{R}: Target creature can't block this creature this turn."),
        )
}
