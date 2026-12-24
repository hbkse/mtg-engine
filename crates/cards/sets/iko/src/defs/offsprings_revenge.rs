use crate::helpers::*;
use crate::ids::OFFSPRINGS_REVENGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Offspring's Revenge: At the beginning of combat on your turn, exile target red, white, or black creature card from your graveyard. Create a token that's a copy of that card, except it's 1/1. It gains haste until your next turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(OFFSPRINGS_REVENGE, "Offspring's Revenge", "{2}{R}{W}{B}").with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::object(
                creature_card_in_your_graveyard()
                    .color(Color::Red)
                    .color(Color::White)
                    .color(Color::Black),
            )],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                // Rule 400.7j: the copy is of the card as it was exiled.
                token_copy(
                    Objects::named("exiled"),
                    CopyExceptions {
                        power_toughness: Some((1, 1)),
                        ..Default::default()
                    },
                ).named("created"),
                Effect::UntilYourNextTurn(Box::new(Effect::gain_keyword(
                    Objects::named("created"),
                    Keyword::Haste,
                ))),
            ]),
        )
        .with_text("At the beginning of combat on your turn, exile target red, white, or black creature card from your graveyard. Create a token that's a copy of that card, except it's 1/1. It gains haste until your next turn."),
    )
}
