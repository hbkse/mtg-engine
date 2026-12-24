use crate::helpers::*;
use crate::ids::KAMI_OF_JEALOUS_THIRST;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};

// Kami of Jealous Thirst: Deathtouch
// {4}{B}: Each opponent loses 2 life and you gain 2 life. This ability costs {4}{B} less to activate if you've drawn three or more cards this turn. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KAMI_OF_JEALOUS_THIRST,
        "Kami of Jealous Thirst",
        "{2}{B}",
        &["Spirit"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::Activated(ActivatedAbility {
            once_per_turn: true,
            ..ActivatedAbility::new(vec![mana("{4}{B}")], vec![], drain(2)).costing_mana_less_if(
                "{4}{B}",
                Condition::AmountAtLeast {
                    amount: Amount::cards_drawn_this_turn(),
                    n: 3,
                },
            )
        })
        .with_text("{4}{B}: Each opponent loses 2 life and you gain 2 life. This ability costs {4}{B} less to activate if you've drawn three or more cards this turn. Activate only once each turn."),
    )
}
