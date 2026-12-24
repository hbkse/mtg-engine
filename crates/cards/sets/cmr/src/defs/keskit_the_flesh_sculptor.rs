use crate::helpers::*;
use crate::ids::KESKIT_THE_FLESH_SCULPTOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Keskit, the Flesh Sculptor: {T}, Sacrifice three other artifacts and/or creatures: Look at the top three cards of your library. Put two of them into your hand and the other into your graveyard.
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    let sacrifice = || Cost::SacrificeMatching(artifact_or_creature().you_control().other());
    CardDefinition::creature(
        KESKIT_THE_FLESH_SCULPTOR,
        "Keskit, the Flesh Sculptor",
        "{2}{B}",
        &["Phyrexian", "Human", "Artificer"],
        1,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Partner])
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, sacrifice(), sacrifice(), sacrifice()],
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(3),
                filter: ObjectFilter::card_in_library(),
                min: 2,
                max: 2,
                destination: CardDestination::Hand,
                rest: RestDestination::Graveyard,
                together: vec![],
            },
        )
        .with_text("{T}, Sacrifice three other artifacts and/or creatures: Look at the top three cards of your library. Put two of them into your hand and the other into your graveyard."),
    )
}
