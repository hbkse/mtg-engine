use crate::helpers::*;
use crate::ids::LEAPFROG;
use mtg_engine_core::ability::Who;
use mtg_engine_core::ability::{Ability, Keyword::Flying, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Leapfrog: This creature has flying as long as you've cast an instant or sorcery spell this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LEAPFROG, "Leapfrog", "{2}{U}", &["Frog"], 3, 1).with_ability(
        Ability::as_long_as(
            Condition::happened_this_turn(EventFilter::cast(Who::You, instant_or_sorcery_spell())),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(Flying)),
            },
        ),
    )
}
