use crate::ids::DEEPCHANNEL_MENTOR;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Deepchannel Mentor: Blue creatures you control can't be blocked.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEEPCHANNEL_MENTOR,
        "Deepchannel Mentor",
        "{5}{U}",
        &["Merfolk", "Rogue"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::creature().you_control().color(Color::Blue),
        restriction: Restriction::CantBeBlocked,
    }))
}
