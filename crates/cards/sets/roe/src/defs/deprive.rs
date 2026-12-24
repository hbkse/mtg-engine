use crate::ids::DEPRIVE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Deprive: As an additional cost to cast this spell, return a land you control to its owner's hand.
// Counter target spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DEPRIVE, "Deprive", "{U}{U}")
        .with_ability(Ability::AdditionalCost(Cost::ReturnMatching {
            filter: ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
            count: 1,
        }))
        .spell(vec![TargetSpec::spell()], Effect::counter(0))
}
