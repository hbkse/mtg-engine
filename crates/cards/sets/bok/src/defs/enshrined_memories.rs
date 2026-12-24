use crate::ids::ENSHRINED_MEMORIES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::effect::CardSource;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::RestDestination;
use mtg_engine_core::target::ObjectFilter;

// Enshrined Memories: Reveal the top X cards of your library. Put all creature cards revealed this way into your hand and the rest on the bottom of your library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ENSHRINED_MEMORIES, "Enshrined Memories", "{X}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Reveal(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::X),
            }),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibraryAmount(Amount::X),
                filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                min: u32::MAX,
                max: u32::MAX,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryAnyOrder,
                together: vec![],
            },
        ]),
    )
}
