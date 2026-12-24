use crate::ids::PULVERIZE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;

// Pulverize: You may sacrifice two Mountains rather than pay this spell's mana cost.
// Destroy all artifacts.
pub fn card() -> CardDefinition {
    let mountain = || Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Mountain"));
    CardDefinition::sorcery(PULVERIZE, "Pulverize", "{4}{R}{R}")
        // Rule 118.9: an alternative cost with no mana in it.
        .with_ability(Ability::AlternativeCost {
            cost: ManaCost::default(),
            condition: None,
            additional: vec![mountain(), mountain()],
            spend_only_mana_from: None,
        })
        .spell(
            vec![],
            Effect::Destroy(Objects::Matching(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )),
        )
}
