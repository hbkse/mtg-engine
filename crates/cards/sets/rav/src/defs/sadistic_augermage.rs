use crate::ids::SADISTIC_AUGERMAGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Sadistic Augermage: When this creature dies, each player puts a card from their hand on top of their library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SADISTIC_AUGERMAGE,
        "Sadistic Augermage",
        "{2}{B}",
        &["Human", "Wizard"],
        3,
        1,
    )
    .with_ability(
        Ability::when_dies(Effect::each_player_finds(
            PlayerRef::EachPlayer,
            Effect::ChooseCards {
                chooser: PlayerRef::ThatPlayer,
                from: CardSource::HandOf(PlayerRef::ThatPlayer),
                filter: ObjectFilter::card_in_hand(),
                min: 1,
                max: 1,
                destination: CardDestination::TopOfLibrary,
                rest: RestDestination::Stay,
                together: vec![],
            },
        ))
        .with_text("When this creature dies, each player puts a card from their hand on top of their library."),
    )
}
