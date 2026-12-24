use crate::helpers::*;
use crate::ids::MOON_EATING_DOG;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Moon-Eating Dog: As long as you control a Yanling planeswalker, this creature has flying. (It can't be blocked except by creatures with flying or reach.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(MOON_EATING_DOG, "Moon-Eating Dog", "{3}{U}", &["Dog"], 3, 3)
        .with_ability(Ability::as_long_as(
            control_at_least(planeswalker().subtype("Yanling"), 1),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(Keyword::Flying)),
            },
        ))
}
