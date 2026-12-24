use crate::helpers::*;
use crate::ids::HARVEST_WURM;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Harvest Wurm: When this creature enters, sacrifice it unless you return a basic land card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    let basic = || {
        ObjectFilter::card_in_graveyard()
            .you_own()
            .with_type(CardType::Land)
            .supertype(Supertype::Basic)
    };
    CardDefinition::creature(HARVEST_WURM, "Harvest Wurm", "{1}{G}", &["Wurm"], 3, 2).with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Perform {
                    effect: Box::new(Effect::seq(vec![
                        Effect::choose_objects(PlayerRef::Controller, basic(), 1).named("chosen"),
                        Effect::ReturnToHand(Objects::named("chosen")),
                    ])),
                    payable: Some(one_exists(basic())),
                },
                then: None,
                otherwise: Some(Box::new(Effect::sacrifice(Objects::Matching(
                    ObjectFilter::attached_self(),
                )))),
            },
        )
        .with_text("When this creature enters, sacrifice it unless you return a basic land card from your graveyard to your hand."),
    )
}
