use crate::helpers::*;
use crate::ids::GHASTLY_REMAINS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Ghastly Remains: Amplify 1 (As this creature enters, put a +1/+1 counter on it for each Zombie card you reveal in your hand.)
// At the beginning of your upkeep, if this card is in your graveyard, you may pay {B}{B}{B}. If you do, return it to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GHASTLY_REMAINS,
        "Ghastly Remains",
        "{B}{B}{B}",
        &["Zombie"],
        0,
        0,
    )
    .with_ability(Ability::amplify(1))
    .with_ability(
        Ability::triggered_from_graveyard(
            Trigger::your_upkeep(),
            Some(Condition::this_card_in_your_graveyard()),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{B}{B}{B}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::ReturnToHand(Objects::This))),
                otherwise: None,
            },
        )
        .with_text("At the beginning of your upkeep, if this card is in your graveyard, you may pay {B}{B}{B}. If you do, return it to your hand."),
    )
}
