use crate::ids::ASSEMBLY_WORKER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Assembly-Worker: {T}: Target Assembly-Worker creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ASSEMBLY_WORKER,
        "Assembly-Worker",
        "{3}",
        &["Assembly-Worker"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().subtype("Assembly-Worker"),
            )],
            Effect::pump(0, 1, 1),
        )
        .with_text("{T}: Target Assembly-Worker creature gets +1/+1 until end of turn."),
    )
}
