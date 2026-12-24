use crate::helpers::*;
use crate::ids::CONVERGENCE_OF_DOMINION;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Convergence of Dominion: Dynastic Command Node — As long as you control your commander, activated abilities of cards in your graveyard cost {2} less to activate. This effect can't reduce the mana in that ability's activation cost to less than one mana.
// Translocation Protocols — {3}, {T}: Mill three cards.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CONVERGENCE_OF_DOMINION, "Convergence of Dominion", "{3}")
        // Rule 903.3: "your commander" is the commander of your deck; outside a
        // Commander game there is none.
        .with_ability(Ability::as_long_as(
            control_at_least(
                ObjectFilter::permanent()
                    .commander()
                    .owned_by(ControllerFilter::You),
                1,
            ),
            // Rules 602.2b / 601.2f / 118.7a: never below one mana.
            StaticAbility::activation_cost_reduction(
                ObjectFilter::card_in_graveyard().you_own(),
                Amount::Fixed(2),
            )
            .leaving_at_least(1),
        ))
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap],
                vec![],
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(3),
                },
            )
            .with_text("Translocation Protocols — {3}, {T}: Mill three cards."),
        )
}
