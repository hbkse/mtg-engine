use crate::helpers::*;
use crate::ids::FAITHFUL_PIKEMASTER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Faithful Pikemaster: When this creature enters, scry 2. (Look at the top two cards of your library, then put any number of them on the bottom and the rest on top in any order.)
// As long as it's your turn, this creature has first strike.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FAITHFUL_PIKEMASTER,
        "Faithful Pikemaster",
        "{3}{W}",
        &["Rhino", "Monk", "Soldier"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered(Trigger::this_enters(), vec![], Effect::scry(2))
            .with_text("When this creature enters, scry 2."),
    )
    .with_ability(self_static(
        Condition::YourTurn,
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::FirstStrike)),
        },
    ))
}
