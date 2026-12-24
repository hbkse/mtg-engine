use crate::helpers::*;
use crate::ids::ENDLESS_RANKS_OF_HYDRA;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Endless Ranks of HYDRA: For each opponent, you create a 2/1 black Villain creature token with menace.
// Whenever your commander enters or attacks, you may pay {1}{B}. If you do, return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    // Rule 903.3: "your commander" is the commander of your deck, whoever
    // controls it; outside a Commander game there is none.
    let your_commander = || {
        ObjectFilter::permanent()
            .commander()
            .owned_by(ControllerFilter::You)
    };
    CardDefinition::sorcery(ENDLESS_RANKS_OF_HYDRA, "Endless Ranks of HYDRA", "{3}{B}")
        .spell(
            vec![],
            // Two players: one opponent, so one token.
            Effect::create_tokens(token("msc", token_ids::VILLAIN), 1),
        )
        .with_ability(
            Ability::triggered_from_graveyard(
                Trigger::AnyOf(vec![
                    Trigger::enters(your_commander()),
                    Trigger::attacks(your_commander()),
                ]),
                None,
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{1}{B}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::ReturnToHand(Objects::This))),
                    otherwise: None,
                },
            )
            .with_text("Whenever your commander enters or attacks, you may pay {1}{B}. If you do, return this card from your graveyard to your hand."),
        )
}
