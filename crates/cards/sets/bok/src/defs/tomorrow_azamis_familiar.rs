use crate::ids::TOMORROW_AZAMIS_FAMILIAR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Instead;
use mtg_engine_core::ability::ProposedEvent;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::effect::CardSource;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::RestDestination;
use mtg_engine_core::target::ObjectFilter;

// Tomorrow, Azami's Familiar: If you would draw a card, look at the top three cards of your library instead. Put one of those cards into your hand and the rest on the bottom of your library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOMORROW_AZAMIS_FAMILIAR,
        "Tomorrow, Azami's Familiar",
        "{5}{U}",
        &["Spirit"],
        1,
        5,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::Draw {
            who: Who::You,
            condition: None,
            already_drawn: 0,
        },
        instead: Instead::Effect(Box::new(Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(3),
            filter: ObjectFilter::card_in_library(),
            min: 1,
            max: 1,
            destination: CardDestination::Hand,
            rest: RestDestination::BottomOfLibraryAnyOrder,
            together: vec![],
        })),
    }))
}
