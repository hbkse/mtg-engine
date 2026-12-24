use crate::helpers::*;
use crate::ids::SCOUR_THE_LABORATORY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};

// Scour the Laboratory: Delirium — This spell costs {2} less to cast if there are four or more card types among cards in your graveyard.
// Draw three cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SCOUR_THE_LABORATORY, "Scour the Laboratory", "{4}{U}{U}")
        .with_ability(Ability::CostsLessMana {
            mana: cost("{2}"),
            times: Amount::IfElse {
                condition: Box::new(delirium()),
                then: Box::new(Amount::Fixed(1)),
                otherwise: Box::new(Amount::Fixed(0)),
            },
        })
        .spell(vec![], Effect::draw(3))
}
