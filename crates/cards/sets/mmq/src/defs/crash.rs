use crate::ids::CRASH;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Crash: You may sacrifice a Mountain rather than pay this spell's mana cost.
// Destroy target artifact.
pub fn card() -> CardDefinition {
    let mountain = || Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Mountain"));
    CardDefinition::instant(CRASH, "Crash", "{2}{R}")
        // Rule 118.9: an alternative cost with no mana in it.
        .with_ability(Ability::AlternativeCost {
            cost: ManaCost::default(),
            condition: None,
            additional: vec![mountain()],
            spend_only_mana_from: None,
        })
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
}
