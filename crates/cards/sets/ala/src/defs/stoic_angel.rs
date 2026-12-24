use crate::ids::STOIC_ANGEL;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Stoic Angel: Flying, vigilance
// Players can't untap more than one creature during their untap steps.
pub fn card() -> CardDefinition {
    CardDefinition::creature(STOIC_ANGEL, "Stoic Angel", "{1}{G}{W}{U}", &["Angel"], 3, 4)
        .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
        .with_ability(Ability::Static(StaticAbility::UntapLimit {
            who: Who::Any,
            filter: ObjectFilter::creature(),
            max: 1,
        }))
}
