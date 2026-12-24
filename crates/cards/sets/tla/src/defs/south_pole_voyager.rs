use crate::helpers::another_ally_enters;
use crate::ids::SOUTH_POLE_VOYAGER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};

// South Pole Voyager: Whenever this creature or another Ally you control enters, you gain 1 life. If this is the second time this ability has resolved this turn, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOUTH_POLE_VOYAGER,
        "South Pole Voyager",
        "{1}{W}",
        &["Human", "Scout", "Ally"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), another_ally_enters()]),
            vec![],
            Effect::seq(vec![
                Effect::gain_life(1),
                Effect::when(
                    Condition::AmountEquals {
                        amount: Amount::ThisAbilityResolutionsThisTurn,
                        n: 2,
                    },
                    Effect::draw(1),
                ),
            ]),
        )
        .with_text("Whenever this creature or another Ally you control enters, you gain 1 life. If this is the second time this ability has resolved this turn, draw a card."),
    )
}
