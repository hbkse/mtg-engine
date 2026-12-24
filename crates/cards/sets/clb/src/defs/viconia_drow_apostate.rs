use crate::helpers::*;
use crate::ids::VICONIA_DROW_APOSTATE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Viconia, Drow Apostate: At the beginning of your upkeep, if there are four or more creature cards in your graveyard, return a creature card at random from your graveyard to your hand.
// Choose a Background (You can have a Background as a second commander.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
    VICONIA_DROW_APOSTATE,
    "Viconia, Drow Apostate",
    "{2}{B}",
    &["Elf", "Cleric"],
    2,
    3,
)
.legendary()
.with_keywords(&[Keyword::ChooseABackground])
.with_ability(
    Ability::triggered_if(
        Trigger::your_upkeep(),
        Condition::AmountAtLeast {
            amount: count(creature_card_in_your_graveyard()),
            n: 4,
        },
        vec![],
        Effect::seq(vec![
            Effect::ChooseAtRandom {
                among: Objects::Matching(ObjectFilter::card_in_graveyard().you_own()),
                filter: creature_card_in_your_graveyard(),
                count: 1,
            }
            .named("chosen"),
            Effect::ReturnToHand(Objects::named("chosen")),
        ]),
    )
    .with_text("At the beginning of your upkeep, if there are four or more creature cards in your graveyard, return a creature card at random from your graveyard to your hand."),
)
}
