use crate::helpers::*;
use crate::ids::TIDAL_BORE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tidal Bore: You may return an Island you control to its owner's hand rather than pay this spell's mana cost.
// You may tap or untap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TIDAL_BORE, "Tidal Bore", "{1}{U}")
        .spell(
            vec![TargetSpec::creature()],
            Effect::Optional {
                effect: Box::new(Effect::ChoiceOf(vec![
                    Effect::Tap(Objects::Target(0)),
                    Effect::Untap(Objects::Target(0)),
                ])),
            },
        )
        // Rule 118.9: an alternative cost.
        .with_ability(Ability::AlternativeCost {
            cost: ManaCost::default(),
            condition: None,
            additional: vec![Cost::return_permanents(
                ObjectFilter::permanent().subtype("Island").you_control(),
                1,
            )],
            spend_only_mana_from: None,
        })
}
