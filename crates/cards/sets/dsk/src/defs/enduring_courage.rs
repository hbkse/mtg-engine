use crate::helpers::*;
use crate::ids::ENDURING_COURAGE;
use mtg_engine_core::ability::{Ability, Keyword::Haste};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};

// Enduring Courage: Whenever another creature you control enters, it gets +2/+0 and gains haste until end of turn.
// When Enduring Courage dies, if it was a creature, return it to the battlefield under its owner's control. It's an enchantment. (It's not a creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ENDURING_COURAGE,
        "Enduring Courage",
        "{2}{R}{R}",
        &["Dog", "Glimmer"],
        3,
        3,
    )
    .also_type(CardType::Enchantment)
    .with_ability(
        Ability::triggered(
            another_creature_enters(),
            vec![],
            Effect::seq(vec![
                Effect::pump(Objects::Triggering, 2, 0),
                Effect::gain_keyword(Objects::Triggering, Haste),
            ]),
        )
        .with_text("Whenever another creature you control enters, it gets +2/+0 and gains haste until end of turn."),
    )
    .with_ability(enduring_return(
        "When Enduring Courage dies, if it was a creature, return it to the battlefield under its owner's control. It's an enchantment.",
    ))
}
