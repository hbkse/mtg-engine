use crate::ids::POUNCING_LYNX;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Pouncing Lynx: During your turn, this creature has first strike.
pub fn card() -> CardDefinition {
    CardDefinition::creature(POUNCING_LYNX, "Pouncing Lynx", "{1}{W}", &["Cat"], 2, 1).with_ability(
        Ability::as_long_as(
            Condition::YourTurn,
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(Keyword::FirstStrike)),
            },
        ),
    )
}
