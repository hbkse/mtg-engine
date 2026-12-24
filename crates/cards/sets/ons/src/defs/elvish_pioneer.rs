use crate::ids::ELVISH_PIONEER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType::Land, Supertype::Basic};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Elvish Pioneer: When this creature enters, you may put a basic land card from your hand onto the battlefield tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELVISH_PIONEER,
        "Elvish Pioneer",
        "{G}",
        &["Elf", "Druid"],
        1,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::HandOf(PlayerRef::Controller),
            filter: ObjectFilter::card_in_hand().with_type(Land).supertype(Basic),
            min: 0,
            max: 1,
            destination: CardDestination::BattlefieldTapped,
            rest: RestDestination::Stay,
            together: vec![],
        })
        .with_text("When this creature enters, you may put a basic land card from your hand onto the battlefield tapped."),
    )
}
