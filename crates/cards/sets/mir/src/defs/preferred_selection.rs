use crate::helpers::*;
use crate::ids::PREFERRED_SELECTION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, ResolutionCost,
    RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Preferred Selection: At the beginning of your upkeep, look at the top two cards of your library. You may sacrifice this enchantment and pay {2}{G}{G}. If you do, put one of those cards into your hand. If you don't, put one of those cards on the bottom of your library.
pub fn card() -> CardDefinition {
    let put_one = |destination| Effect::ChooseCards {
        chooser: PlayerRef::Controller,
        from: CardSource::TopOfLibrary(2),
        filter: ObjectFilter::in_zone(FilterZone::Any),
        min: 1,
        max: 1,
        destination,
        rest: RestDestination::Stay,
        together: vec![],
    };
    CardDefinition::enchantment(PREFERRED_SELECTION, "Preferred Selection", "{2}{G}{G}")
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::seq(vec![
                    Effect::LookAt {
                        what: Objects::TopOfLibrary {
                            of: PlayerRef::Controller,
                            count: Box::new(Amount::Fixed(2)),
                        },
                        player: PlayerRef::Controller,
                    },
                    Effect::PayOrElse {
                        payer: PlayerRef::Controller,
                        cost: ResolutionCost::ManaAndSacrifice {
                            mana: cost("{2}{G}{G}"),
                            filter: ObjectFilter::attached_self(),
                        },
                        then: Some(Box::new(put_one(CardDestination::Hand))),
                        otherwise: Some(Box::new(put_one(
                            CardDestination::BottomOfLibraryAnyOrder,
                        ))),
                    },
                ]),
            )
            .with_text("At the beginning of your upkeep, look at the top two cards of your library. You may sacrifice this enchantment and pay {2}{G}{G}. If you do, put one of those cards into your hand. If you don't, put one of those cards on the bottom of your library."),
        )
}
