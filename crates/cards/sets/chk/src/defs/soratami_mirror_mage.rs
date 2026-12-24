use crate::helpers::*;
use crate::ids::SORATAMI_MIRROR_MAGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Soratami Mirror-Mage: Flying
// {3}, Return three lands you control to their owner's hand: Return target creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SORATAMI_MIRROR_MAGE, "Soratami Mirror-Mage", "{3}{U}", &["Moonfolk", "Wizard"], 2, 1)
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::activated(vec![mana("{3}"), Cost::return_permanents(ObjectFilter::permanent().with_type(CardType::Land).you_control(), 3)], vec![TargetSpec::creature()], Effect::ReturnToHand(Objects::Target(0))).with_text("{3}, Return three lands you control to their owner's hand: Return target creature to its owner's hand."))
}
