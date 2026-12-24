use crate::helpers::*;
use crate::ids::BRISTLEBUD_FARMER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, ResolutionCost,
    RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Bristlebud Farmer: Trample
// When this creature enters, create two Food tokens. (They're artifacts with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// Whenever this creature attacks, you may sacrifice a Food. If you do, mill three cards. You may put a permanent card from among them into your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRISTLEBUD_FARMER,
        "Bristlebud Farmer",
        "{2}{G}{G}",
        &["Plant", "Druid"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("big", token_ids::FOOD), 2))
            .with_text("When this creature enters, create two Food tokens."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached_self()),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::permanent().you_control().subtype("Food"),
                },
                then: Some(Box::new(Effect::seq(vec![
                    Effect::Mill {
                        player: PlayerRef::Controller,
                        count: Amount::Fixed(3),
                    }.named("milled"),
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::Those(Objects::named("milled")),
                        filter: permanent_card(FilterZone::Any),
                        min: 0,
                        max: 1,
                        destination: CardDestination::Hand,
                        rest: RestDestination::Stay,
                        together: vec![],
                    },
                ]))),
                otherwise: None,
            },
        )
        .with_text("Whenever this creature attacks, you may sacrifice a Food. If you do, mill three cards. You may put a permanent card from among them into your hand."),
    )
}
