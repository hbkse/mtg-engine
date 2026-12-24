use crate::helpers::*;
use crate::ids::TRAIL_OF_CRUMBS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, PlayerRef, ResolutionCost, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Trail of Crumbs: When this enchantment enters, create a Food token.
// Whenever you sacrifice a Food, you may pay {1}. If you do, look at the top two cards of your library. You may reveal a permanent card from among them and put it into your hand. Put the rest on the bottom of your library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TRAIL_OF_CRUMBS, "Trail of Crumbs", "{1}{G}")
        .with_ability(
            Ability::when_enters(Effect::create_tokens(token("eld", token_ids::FOOD), 1))
                .with_text("When this enchantment enters, create a Food token."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::sacrificed(ObjectFilter::permanent().subtype("Food").you_control()),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{1}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::TopOfLibrary(2),
                        filter: permanent_card(mtg_engine_core::target::FilterZone::Library),
                        min: 0,
                        max: 1,
                        destination: CardDestination::Hand,
                        rest: RestDestination::BottomOfLibraryAnyOrder,
                        together: vec![],
                    })),
                    otherwise: None,
                },
            )
            .with_text("Whenever you sacrifice a Food, you may pay {1}. If you do, look at the top two cards of your library. You may reveal a permanent card from among them and put it into your hand. Put the rest on the bottom of your library in any order."),
        )
}
