use crate::helpers::*;
use crate::ids::BEHIND_THE_MASK;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Behind the Mask: As an additional cost to cast this spell, you may collect evidence 6. (Exile cards with total mana value 6 or greater from your graveyard.)
// Until end of turn, target artifact or creature becomes an artifact creature with base power and toughness 4/3. If evidence was collected, it has base power and toughness 1/1 until end of turn instead.
pub fn card() -> CardDefinition {
    // Rule 205.1b: "becomes an artifact creature" keeps its other types.
    let becomes = |p, t| Effect::Continuous {
        what: Objects::Target(0),
        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
            add_types: vec![CardType::Artifact, CardType::Creature],
            set_base_pt: Some((p, t)),
            ..Default::default()
        }),
        until_end_of_turn: true,
    };
    CardDefinition::instant(BEHIND_THE_MASK, "Behind the Mask", "{U}")
        .with_ability(Ability::OptionalAdditionalCost(Cost::collect_evidence(6)))
        .spell(
            vec![TargetSpec::object(artifact_or_creature())],
            // Rules 701.59c / 614.15: "instead", judged as it resolves.
            Effect::If {
                condition: Condition::AdditionalCostPaid,
                then: Box::new(becomes(1, 1)),
                otherwise: Some(Box::new(becomes(4, 3))),
            },
        )
}
