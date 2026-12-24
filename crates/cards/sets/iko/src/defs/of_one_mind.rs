use crate::helpers::*;
use crate::ids::OF_ONE_MIND;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Of One Mind: This spell costs {2} less to cast if you control a Human creature and a non-Human creature.
// Draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(OF_ONE_MIND, "Of One Mind", "{2}{U}")
        .with_ability(Ability::CostsLess {
            amount: 2,
            per: None,
            condition: Some(Condition::All(vec![
                you_control_one(creatures_you_control().subtype("Human")),
                you_control_one(creatures_you_control().not_subtype("Human")),
            ])),
        })
        .spell(vec![], Effect::draw(2))
}
