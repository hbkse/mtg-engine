use crate::helpers::*;
use crate::ids::OF_HERBS_AND_STEWED_RABBIT;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Of Herbs and Stewed Rabbit: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Put a +1/+1 counter on up to one target creature. Create a Food token.
// II — Draw a card. Create a Food token.
// III — Create a 1/1 white Halfling creature token for each Food you control.
pub fn card() -> CardDefinition {
    let food = || Effect::create_tokens(token("ltc", token_ids::FOOD), 1);
    CardDefinition::saga(
        OF_HERBS_AND_STEWED_RABBIT,
        "Of Herbs and Stewed Rabbit",
        "{2}{W}",
    )
    .with_ability(
        Ability::chapter(
            &[1],
            vec![TargetSpec::creature().optional()],
            Effect::seq(vec![plus_one_counter_on(Objects::Target(0)), food()]),
        )
        .with_text("I — Put a +1/+1 counter on up to one target creature. Create a Food token."),
    )
    .with_ability(
        Ability::chapter(&[2], vec![], Effect::seq(vec![Effect::draw(1), food()]))
            .with_text("II — Draw a card. Create a Food token."),
    )
    .with_ability(
        Ability::chapter(
            &[3],
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("ltc", token_ids::HALFLING),
                count(ObjectFilter::permanent().subtype("Food").you_control()),
            ),
        )
        .with_text("III — Create a 1/1 white Halfling creature token for each Food you control."),
    )
}
