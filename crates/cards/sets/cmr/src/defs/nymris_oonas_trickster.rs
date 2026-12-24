use crate::helpers::*;
use crate::ids::NYMRIS_OONAS_TRICKSTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Nymris, Oona's Trickster: Flash
// Flying
// Whenever you cast your first spell during each opponent's turn, look at the top two cards of your library. Put one of those cards into your hand and the other into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NYMRIS_OONAS_TRICKSTER, "Nymris, Oona's Trickster", "{3}{U}{B}", &["Faerie", "Knight"], 1, 6)
    .legendary()
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
    .with_ability(
        Ability::triggered(
            first_spell_on_opponents_turn(),
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(2),
                filter: ObjectFilter::card_in_library(),
                min: 1,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::Graveyard,
                together: vec![],
            },
        )
        .with_text("Whenever you cast your first spell during each opponent's turn, look at the top two cards of your library. Put one of those cards into your hand and the other into your graveyard."),
    )
}
