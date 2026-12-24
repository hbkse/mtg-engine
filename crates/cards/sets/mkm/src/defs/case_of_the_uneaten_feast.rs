use crate::helpers::*;
use crate::ids::CASE_OF_THE_UNEATEN_FEAST;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Case of the Uneaten Feast: Whenever a creature you control enters, you gain 1 life.
// To solve — You've gained 5 or more life this turn. (If unsolved, solve at the beginning of your end step.)
// Solved — Sacrifice this Case: Creature cards in your graveyard gain "You may cast this card from your graveyard" until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::case(CASE_OF_THE_UNEATEN_FEAST, "Case of the Uneaten Feast", "{W}")
        .with_ability(
            Ability::triggered(
                Trigger::enters(creatures_you_control()),
                vec![],
                Effect::gain_life(1),
            )
            .with_text("Whenever a creature you control enters, you gain 1 life."),
        )
        .to_solve(
            "You've gained 5 or more life this turn.",
            Condition::AmountAtLeast {
                amount: Amount::life_gained_this_turn(),
                n: 5,
            },
        )
        // Rule 611.2c: the cards are fixed as it resolves.
        .solved(
            Ability::activated(
                vec![Cost::SacrificeThis],
                vec![],
                Effect::Continuous {
                    what: Objects::Matching(creature_card_in_your_graveyard()),
                    kind: ContinuousEffectKind::GainAbility(Box::new(
                        Ability::CastFromGraveyardWithCosts(vec![]),
                    )),
                    until_end_of_turn: true,
                },
            )
            .with_text("Sacrifice this Case: Creature cards in your graveyard gain \"You may cast this card from your graveyard\" until end of turn."),
        )
}
