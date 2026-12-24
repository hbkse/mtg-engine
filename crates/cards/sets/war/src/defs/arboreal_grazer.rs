use crate::ids::ARBOREAL_GRAZER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Arboreal Grazer: Reach
// When this creature enters, you may put a land card from your hand onto the battlefield tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARBOREAL_GRAZER,
        "Arboreal Grazer",
        "{G}",
        &["Sloth", "Beast"],
        0,
        3,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::when_enters(Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::HandOf(PlayerRef::Controller),
            filter: ObjectFilter::card_in_hand().with_type(CardType::Land),
            min: 0,
            max: 1,
            destination: CardDestination::BattlefieldTapped,
            rest: RestDestination::Stay,
            together: vec![],
        })
        .with_text("When this creature enters, you may put a land card from your hand onto the battlefield tapped."),
    )
}
