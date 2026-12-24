use crate::ids::CREAM_OF_THE_CROP;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, Quantity, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Cream of the Crop: Whenever a creature you control enters, you may look at the top X cards of your library, where X is that creature's power. If you do, put one of those cards on top of your library and the rest on the bottom of your library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CREAM_OF_THE_CROP, "Cream of the Crop", "{1}{G}").with_ability(
        // Its power is read as this resolves, or as it last existed if it has
        // left (608.2h).
        Ability::triggered(
            Trigger::enters(ObjectFilter::creature().you_control()),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibraryAmount(Amount::Quantity {
                        of: Objects::Triggering,
                        what: Quantity::Power,
                    }),
                    filter: ObjectFilter::card_in_library(),
                    min: 1,
                    max: 1,
                    destination: CardDestination::TopOfLibrary,
                    rest: RestDestination::BottomOfLibraryAnyOrder,
                    together: vec![],
                }),
            },
        )
        .with_text("Whenever a creature you control enters, you may look at the top X cards of your library, where X is that creature's power. If you do, put one of those cards on top of your library and the rest on the bottom of your library in any order."),
    )
}
