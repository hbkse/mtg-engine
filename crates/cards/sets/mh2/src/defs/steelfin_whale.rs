use crate::ids::STEELFIN_WHALE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Steelfin Whale: Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
// Whenever an artifact you control enters, untap this creature.
pub fn card() -> CardDefinition {
    let artifact = || ObjectFilter::permanent().with_type(CardType::Artifact);
    CardDefinition::creature(STEELFIN_WHALE, "Steelfin Whale", "{5}{U}", &["Whale"], 3, 4)
        .with_ability(Ability::Affinity(artifact()))
        .with_ability(
            Ability::triggered(
                Trigger::enters(artifact().you_control()),
                vec![],
                Effect::Untap(Objects::This),
            )
            .with_text("Whenever an artifact you control enters, untap this creature."),
        )
}
