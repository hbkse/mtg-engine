use crate::ids::VIEWPOINT_SYNCHRONIZATION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Viewpoint Synchronization: Freerunning {2}{G} (You may cast this spell for its freerunning cost if you dealt combat damage to a player this turn with an Assassin or commander.)
// Search your library for up to three basic land cards and reveal them. Put two of them onto the battlefield tapped and the other into your hand, then shuffle.
pub fn card() -> CardDefinition {
    let found = || ObjectFilter::card_in_library().among(Objects::named("found"));
    CardDefinition::sorcery(
        VIEWPOINT_SYNCHRONIZATION,
        "Viewpoint Synchronization",
        "{4}{G}",
    )
    .with_ability(Ability::freerunning("{2}{G}"))
    .spell(
        vec![],
        Effect::seq(vec![
            Effect::search_library(
                ObjectFilter::basic_land_card_in_library(),
                3,
                CardDestination::Stay,
            )
            .without_shuffle()
            .named("found"),
            // With two or fewer found, all of them.
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: found(),
                count: Amount::Fixed(2),
                add_to_chosen: false,
                per_type: false,
                up_to: false,
                together: vec![],
            }
            .named("picked"),
            Effect::PutOntoBattlefield {
                what: Objects::named("picked"),
                owner_controls: false,
                tapped: true,
                counters: vec![],
                under: None,
                attached_to: None,
            },
            Effect::ReturnToHand(Objects::Matching(found())),
            Effect::Shuffle {
                player: PlayerRef::Controller,
            },
        ]),
    )
}
