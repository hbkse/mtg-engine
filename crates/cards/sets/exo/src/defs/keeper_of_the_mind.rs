use crate::helpers::*;
use crate::ids::KEEPER_OF_THE_MIND;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Keeper of the Mind: {U}, {T}: Choose target opponent who has at least two more cards in hand than you do as you activate this ability. Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KEEPER_OF_THE_MIND,
        "Keeper of the Mind",
        "{U}{U}",
        &["Human", "Wizard"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}"), Cost::Tap],
            vec![TargetSpec::opponent_who_as_chosen(
                Condition::AmountAtLeast {
                    amount: Amount::Minus(
                        Box::new(count(
                            ObjectFilter::card_in_hand().controlled_by_that_player(),
                        )),
                        Box::new(count(ObjectFilter::card_in_hand().you_control())),
                    ),
                    n: 2,
                },
            )],
            Effect::draw(1),
        )
        .with_text("{U}, {T}: Choose target opponent who has at least two more cards in hand than you do as you activate this ability. Draw a card."),
    )
}
