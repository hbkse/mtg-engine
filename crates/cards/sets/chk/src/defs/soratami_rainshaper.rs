use crate::helpers::*;
use crate::ids::SORATAMI_RAINSHAPER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Soratami Rainshaper: Flying
// {3}, Return a land you control to its owner's hand: Target creature you control gains shroud until end of turn. (It can't be the target of spells or abilities.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SORATAMI_RAINSHAPER, "Soratami Rainshaper", "{2}{U}", &["Moonfolk", "Wizard"], 2, 1)
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::activated(vec![mana("{3}"), Cost::return_permanent(ObjectFilter::permanent().with_type(CardType::Land).you_control())], vec![TargetSpec::object(creatures_you_control())], Effect::gain_keyword(Objects::Target(0), Keyword::Shroud)).with_text("{3}, Return a land you control to its owner's hand: Target creature you control gains shroud until end of turn. (It can't be the target of spells or abilities.)"))
}
