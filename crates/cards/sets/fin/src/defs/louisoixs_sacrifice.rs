use crate::helpers::*;
use crate::ids::LOUISOIXS_SACRIFICE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ControllerFilter, TargetFilter, TargetSpec};

// Louisoix's Sacrifice: As an additional cost to cast this spell, sacrifice a legendary creature or pay {2}.
// Counter target activated ability, triggered ability, or noncreature spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LOUISOIXS_SACRIFICE, "Louisoix's Sacrifice", "{U}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeOrPay {
            filter: creatures_you_control().supertype(mtg_engine_core::card::Supertype::Legendary),
            mana: cost("{2}"),
        }))
        .spell(
            vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
                TargetFilter::stack_ability(ControllerFilter::Any),
                TargetFilter::Object(noncreature_spell()),
            ]))],
            Effect::counter(0),
        )
}
