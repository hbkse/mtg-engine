use crate::ids::CALL_TO_THE_KINDRED;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, SharedQuality};

// Call to the Kindred: Enchant creature
// At the beginning of your upkeep, you may look at the top five cards of your library. If you do, you may put a creature card that shares a creature type with enchanted creature from among them onto the battlefield, then you put the rest of those cards on the bottom of your library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::aura(CALL_TO_THE_KINDRED, "Call to the Kindred", "{3}{U}", ObjectFilter::creature()).with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(5),
                filter: ObjectFilter::card_in_library()
                    .with_type(CardType::Creature)
                    .shares(SharedQuality::CreatureType, ObjectFilter::attached()),
                min: 0,
                max: 1,
                destination: CardDestination::Battlefield,
                rest: RestDestination::BottomOfLibraryAnyOrder,
                together: vec![],
            },
        )
        .with_text("At the beginning of your upkeep, you may look at the top five cards of your library. If you do, you may put a creature card that shares a creature type with enchanted creature from among them onto the battlefield, then you put the rest of those cards on the bottom of your library in any order."),
    )
}
