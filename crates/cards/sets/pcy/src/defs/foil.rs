use crate::helpers::*;
use crate::ids::FOIL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Foil: You may discard an Island card and another card rather than pay this spell's mana cost.
// Counter target spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FOIL, "Foil", "{2}{U}{U}")
        // Rule 118.9: an alternative cost.
        .with_ability(Ability::AlternativeCost {
            cost: cost("{0}"),
            condition: None,
            additional: vec![
                Cost::DiscardMatching(ObjectFilter::card_in_hand().subtype("Island")),
                Cost::DiscardCard,
            ],
            spend_only_mana_from: None,
        })
        .spell(vec![TargetSpec::spell()], Effect::counter(0))
}
