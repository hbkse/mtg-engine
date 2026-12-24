use crate::ids::EPHARAS_DISPERSAL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ephara's Dispersal: This spell costs {2} less to cast if it targets an attacking creature.
// Return target creature to its owner's hand. Surveil 2. (Look at the top two cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(EPHARAS_DISPERSAL, "Ephara's Dispersal", "{2}{U}")
        // Rule 601.2f: determined with the chosen target.
        .with_ability(Ability::CostsLess {
            amount: 2,
            per: None,
            condition: Some(Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::creature().attacking(),
            }),
        })
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::Target(0)),
                Effect::surveil(2),
            ]),
        )
}
