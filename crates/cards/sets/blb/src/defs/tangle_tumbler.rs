use crate::helpers::*;
use crate::ids::TANGLE_TUMBLER;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Vigilance};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tangle Tumbler: Vigilance
// {3}, {T}: Put a +1/+1 counter on target creature.
// Tap two untapped tokens you control: This Vehicle becomes an artifact creature until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TANGLE_TUMBLER, "Tangle Tumbler", "{3}")
        .with_subtypes(&["Vehicle"])
        .with_pt(6, 6)
        .with_keywords(&[Vigilance])
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap],
                vec![TargetSpec::creature()],
                plus_one_counter(Objects::Target(0)),
            )
            .with_text("{3}, {T}: Put a +1/+1 counter on target creature."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::tap_matching(ObjectFilter::permanent()
                        .you_control()
                        .token(true)
                        .tapped(false), 2)],
                vec![],
                becomes_artifact_creature(Objects::This, true),
            )
            .with_text("Tap two untapped tokens you control: This Vehicle becomes an artifact creature until end of turn."),
        )
}
