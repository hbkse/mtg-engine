use crate::helpers::*;
use crate::ids::OLD_ONE_EYE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Trample, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::turn::Step;

// Old One Eye: Trample
// Other creatures you control have trample.
// When Old One Eye enters, create a 5/5 green Tyranid creature token.
// Fast Healing — At the beginning of your first main phase, you may discard two cards. If you do, return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(OLD_ONE_EYE, "Old One Eye", "{5}{G}", &["Tyranid"], 6, 6)
        .legendary()
        .with_keywords(&[Trample])
        .with_ability(Ability::grant(creatures_you_control().other(), Trample))
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("40k", token_ids::TYRANID_5_5_GREEN),
                    Amount::Fixed(1),
                ),
            )
            .with_text("When Old One Eye enters, create a 5/5 green Tyranid creature token."),
        )
        .with_ability(
            // Rules 113.6j / 505.1a: from the graveyard, as the precombat main phase begins.
            Ability::triggered_from_graveyard(
                Trigger::step_begins(Step::PrecombatMain, Who::You),
                None,
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Discard { count: 2 },
                    then: Some(Box::new(Effect::ReturnToHand(Objects::This))),
                    otherwise: None,
                },
            )
            .with_text("Fast Healing — At the beginning of your first main phase, you may discard two cards. If you do, return this card from your graveyard to your hand."),
        )
}
