use crate::helpers::*;
use crate::ids::FIREMANE_ANGEL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Firemane Angel: Flying, first strike
// At the beginning of your upkeep, if Firemane Angel is in your graveyard or on the battlefield, you may gain 1 life.
// {6}{R}{R}{W}{W}: Return this card from your graveyard to the battlefield. Activate only during your upkeep.
pub fn card() -> CardDefinition {
    let text = "At the beginning of your upkeep, if Firemane Angel is in your graveyard or on the battlefield, you may gain 1 life.";
    CardDefinition::creature(FIREMANE_ANGEL, "Firemane Angel", "{3}{R}{W}{W}", &["Angel"], 4, 3)
        .with_keywords(&[Keyword::Flying, Keyword::FirstStrike])
        .with_ability(
            Ability::triggered_if(
                Trigger::your_upkeep(),
                Condition::this_on_battlefield(),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::gain_life(1)),
                },
            )
            .with_text(text),
        )
        .with_ability(
            Ability::triggered_from_graveyard(
                Trigger::your_upkeep(),
                Some(Condition::this_card_in_your_graveyard()),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::gain_life(1)),
                },
            )
            .with_text(text),
        )
        .with_ability(graveyard_ability(
            vec![mana("{6}{R}{R}{W}{W}")],
            Effect::put_onto_battlefield(Objects::This),
            Some(Condition::All(vec![
                Condition::YourTurn,
                Condition::DuringStep(mtg_engine_core::turn::Step::Upkeep),
            ])),
            "{6}{R}{R}{W}{W}: Return this card from your graveyard to the battlefield. Activate only during your upkeep.",
        ))
}
