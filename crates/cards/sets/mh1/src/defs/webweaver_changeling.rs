use crate::helpers::*;
use crate::ids::WEBWEAVER_CHANGELING;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Webweaver Changeling: Changeling (This card is every creature type.)
// Reach
// When this creature enters, if there are three or more creature cards in your graveyard, you gain 5 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WEBWEAVER_CHANGELING,
        "Webweaver Changeling",
        "{3}{G}{G}",
        &["Shapeshifter"],
        3,
        5,
    )
    .with_keywords(&[Keyword::Changeling, Keyword::Reach])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::AmountAtLeast {
                amount: count(creature_card_in_your_graveyard()),
                n: 3,
            },
            vec![],
            Effect::gain_life(5),
        )
        .with_text("When this creature enters, if there are three or more creature cards in your graveyard, you gain 5 life."),
    )
}
