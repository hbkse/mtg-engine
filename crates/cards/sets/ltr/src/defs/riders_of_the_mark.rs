use crate::helpers::*;
use crate::ids::RIDERS_OF_THE_MARK;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Riders of the Mark: Affinity for Humans (This spell costs {1} less to cast for each Human you control.)
// Trample, haste
// At the beginning of your end step, if this creature attacked this turn, return it to its owner's hand. If you do, create a number of 1/1 white Human Soldier creature tokens equal to its toughness.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RIDERS_OF_THE_MARK, "Riders of the Mark", "{6}{R}", &["Human", "Knight"], 7, 4)
        .with_ability(Ability::Affinity(
            ObjectFilter::permanent().subtype("Human"),
        ))
        .with_keywords(&[Keyword::Trample, Keyword::Haste])
        .with_ability(
            Ability::triggered_if(
                Trigger::your_end_step(),
                Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::attached_self().attacked_this_turn(),
                },
                vec![],
                Effect::seq(vec![
                    // "Its toughness" is as it last existed on the battlefield.
                    Effect::call_amount(
                        "toughness",
                        Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Toughness,
                        },
                    ),
                    Effect::ReturnToHand(Objects::Matching(ObjectFilter::attached_self()))
                        .named("returned"),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("returned"),
                            n: 1,
                        },
                        Effect::create_tokens_for(
                            PlayerRef::Controller,
                            token("ltr", token_ids::HUMAN_SOLDIER_1_1_WHITE),
                            Amount::named("toughness"),
                        ),
                    ),
                ]),
            )
            .with_text("At the beginning of your end step, if this creature attacked this turn, return it to its owner's hand. If you do, create a number of 1/1 white Human Soldier creature tokens equal to its toughness."),
        )
}
