use crate::helpers::*;
use crate::ids::MR_HOUSE_PRESIDENT_AND_CEO;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::ObjectFilter;

// Mr. House, President and CEO: Whenever you roll a 4 or higher, create a 3/3 colorless Robot artifact creature token. If you rolled 6 or higher, instead create that token and a Treasure token.
// {4}, {T}: Roll a six-sided die plus an additional six-sided die for each mana from Treasures spent to activate this ability.
pub fn card() -> CardDefinition {
    let robot = || Effect::create_tokens(token("pip", token_ids::ROBOT_3_3_COLORLESS), 1);
    // One roll of 1 + N dice (rule 706.1).
    let dice = Amount::Plus(
        Box::new(Amount::ManaSpentToActivate(ManaSpent::FromSources(
            ObjectFilter::permanent().subtype("Treasure"),
        ))),
        1,
    );
    CardDefinition::creature(
        MR_HOUSE_PRESIDENT_AND_CEO,
        "Mr. House, President and CEO",
        "{R}{W}{B}",
        &["Human"],
        0,
        4,
    )
    .legendary()
    .also_type(CardType::Artifact)
    .with_ability(
        // Rule 706.2: the result, modifiers applied, of each die.
        Ability::triggered(
            Trigger::On(EventFilter::rolled_dice(Who::You).with(EventPredicate::AmountAtLeast(4))),
            vec![],
            Effect::if_else(
                Condition::AmountAtLeast {
                    amount: Amount::EventAmount,
                    n: 6,
                },
                Effect::create_together(vec![
                    robot(),
                    Effect::create_tokens(token("pip", token_ids::TREASURE), 1),
                ]),
                robot(),
            ),
        )
        .with_text("Whenever you roll a 4 or higher, create a 3/3 colorless Robot artifact creature token. If you rolled 6 or higher, instead create that token and a Treasure token."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{4}"), Cost::Tap],
            vec![],
            Effect::roll_dice(dice, 6),
        )
        .with_text("{4}, {T}: Roll a six-sided die plus an additional six-sided die for each mana from Treasures spent to activate this ability."),
    )
}
