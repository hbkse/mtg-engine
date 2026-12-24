use crate::helpers::*;
use crate::ids::DISRUPTION_PROTOCOL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Disruption Protocol: As an additional cost to cast this spell, tap an untapped artifact you control or pay {1}.
// Counter target spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DISRUPTION_PROTOCOL, "Disruption Protocol", "{U}{U}")
        // Rule 118.8: an additional cost with a choice.
        .with_ability(Ability::AdditionalCost(Cost::TapOrPay {
            filter: ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .you_control()
                .tapped(false),
            mana: cost("{1}"),
        }))
        .spell(vec![TargetSpec::spell()], Effect::counter(0))
}
