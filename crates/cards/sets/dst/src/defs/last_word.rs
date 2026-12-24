use crate::ids::LAST_WORD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Last Word: This spell can't be countered.
// Counter target spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LAST_WORD, "Last Word", "{2}{U}{U}")
        .with_ability(Ability::Static(StaticAbility::cant_be_countered(
            ObjectFilter::spell().this(),
        )))
        .spell(vec![TargetSpec::spell()], Effect::counter(0))
}
