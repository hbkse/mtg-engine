use crate::helpers::*;
use crate::ids::WOODLAND_SLEUTH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Woodland Sleuth: Morbid — When this creature enters, if a creature died this turn, return a creature card at random from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WOODLAND_SLEUTH, "Woodland Sleuth", "{3}{G}", &["Human", "Scout"], 2, 3)
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::creature_died_this_turn(),
                vec![],
                Effect::seq(vec![
                    Effect::ChooseAtRandom {
                        among: Objects::Matching(creature_card_in_your_graveyard()),
                        filter: creature_card_in_your_graveyard(),
                        count: 1,
                    }.named("chosen"),
                    Effect::ReturnToHand(Objects::named("chosen")),
                ]),
            )
            .with_text("Morbid — When this creature enters, if a creature died this turn, return a creature card at random from your graveyard to your hand."),
        )
}
