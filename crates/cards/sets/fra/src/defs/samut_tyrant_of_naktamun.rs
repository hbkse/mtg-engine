use crate::ids::SAMUT_TYRANT_OF_NAKTAMUN;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Samut, Tyrant of Naktamun: Instant and sorcery spells you control have split second. (As long as a spell with split second is on the stack, players can't cast spells or activate abilities that aren't mana abilities.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAMUT_TYRANT_OF_NAKTAMUN,
        "Samut, Tyrant of Naktamun",
        "{1}{U}",
        &["Human", "Wizard"],
        2,
        1,
    )
    .legendary()
    .with_ability(Ability::grant(
        ObjectFilter::spell()
            .any_type(&[CardType::Instant, CardType::Sorcery])
            .you_control(),
        SplitSecond,
    ))
}
