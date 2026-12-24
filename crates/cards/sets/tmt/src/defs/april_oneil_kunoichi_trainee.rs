use crate::ids::APRIL_ONEIL_KUNOICHI_TRAINEE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// April O'Neil, Kunoichi Trainee: When April O'Neil enters, scry 2. (Look at the top two cards of your library, then put any number of them on the bottom and the rest on top in any order.)
// April O'Neil can't be blocked by creatures with power 3 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        APRIL_ONEIL_KUNOICHI_TRAINEE,
        "April O'Neil, Kunoichi Trainee",
        "{1}{W}",
        &["Human", "Ninja"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(Trigger::this_enters(), vec![], Effect::scry(2))
            .with_text("When April O'Neil enters, scry 2."),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().min_power(3)),
    }))
}
