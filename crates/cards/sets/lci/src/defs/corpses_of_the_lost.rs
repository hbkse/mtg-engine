use crate::helpers::*;
use crate::ids::CORPSES_OF_THE_LOST;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Corpses of the Lost: Skeletons you control get +1/+0 and have haste.
// When this enchantment enters, create a 2/2 black Skeleton Pirate creature token.
// At the beginning of your end step, if you descended this turn, you may pay 1 life. If you do, return this enchantment to its owner's hand. (You descended if a permanent card was put into your graveyard from anywhere.)
pub fn card() -> CardDefinition {
    let skeletons = || ObjectFilter::permanent().you_control().subtype("Skeleton");
    CardDefinition::enchantment(CORPSES_OF_THE_LOST, "Corpses of the Lost", "{2}{B}")
        .with_ability(Ability::anthem(skeletons(), 1, 0))
        .with_ability(Ability::grant(skeletons(), Keyword::Haste))
        .with_ability(
            Ability::when_enters(Effect::create_tokens(
                token("lci", token_ids::SKELETON_PIRATE),
                1,
            ))
            .with_text("When this enchantment enters, create a 2/2 black Skeleton Pirate creature token."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::your_end_step(),
                Condition::descended_this_turn(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Life {
                        amount: Amount::Fixed(1),
                    },
                    then: Some(Box::new(Effect::ReturnToHand(Objects::Matching(
                        ObjectFilter::attached_self(),
                    )))),
                    otherwise: None,
                },
            )
            .with_text("At the beginning of your end step, if you descended this turn, you may pay 1 life. If you do, return this enchantment to its owner's hand."),
        )
}
