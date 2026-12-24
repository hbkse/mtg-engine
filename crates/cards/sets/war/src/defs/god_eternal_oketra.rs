use crate::helpers::*;
use crate::ids::GOD_ETERNAL_OKETRA;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// God-Eternal Oketra: Double strike
// Whenever you cast a creature spell, create a 4/4 black Zombie Warrior creature token with vigilance.
// When God-Eternal Oketra dies or is put into exile from the battlefield, you may put it into its owner's library third from the top.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOD_ETERNAL_OKETRA,
        "God-Eternal Oketra",
        "{3}{W}{W}",
        &["Zombie", "God"],
        3,
        6,
    )
    .legendary()
    .with_keywords(&[Keyword::DoubleStrike])
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().with_type(CardType::Creature)),
            vec![],
            Effect::create_tokens(token("war", token_ids::ZOMBIE_WARRIOR), 1),
        )
        .with_text("Whenever you cast a creature spell, create a 4/4 black Zombie Warrior creature token with vigilance."),
    )
    .with_ability(god_eternal_return(
        "When God-Eternal Oketra dies or is put into exile from the battlefield, you may put it into its owner's library third from the top.",
    ))
}
