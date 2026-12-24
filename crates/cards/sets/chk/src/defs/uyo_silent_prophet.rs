use crate::helpers::*;
use crate::ids::UYO_SILENT_PROPHET;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Uyo, Silent Prophet: Flying
// {2}, Return two lands you control to their owner's hand: Copy target instant or sorcery spell. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::creature(UYO_SILENT_PROPHET, "Uyo, Silent Prophet", "{4}{U}{U}", &["Moonfolk", "Wizard"], 4, 4)
.legendary()
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::activated(vec![mana("{2}"), Cost::return_permanents(ObjectFilter::permanent().with_type(CardType::Land).you_control(), 2)], vec![TargetSpec::object(instant_or_sorcery_spell())], Effect::copy_spell(0)).with_text("{2}, Return two lands you control to their owner's hand: Copy target instant or sorcery spell. You may choose new targets for the copy."))
}
