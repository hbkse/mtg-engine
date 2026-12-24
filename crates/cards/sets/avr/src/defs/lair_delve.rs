use crate::ids::LAIR_DELVE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Lair Delve: Reveal the top two cards of your library. Put all creature and land cards revealed this way into your hand and the rest on the bottom of your library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LAIR_DELVE, "Lair Delve", "{2}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::reveal_top(Amount::Fixed(2)),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(2),
                filter: ObjectFilter::in_zone(FilterZone::Any)
                    .any_type(&[CardType::Creature, CardType::Land]),
                min: u32::MAX,
                max: u32::MAX,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryAnyOrder,
                together: vec![],
            },
        ]),
    )
}
