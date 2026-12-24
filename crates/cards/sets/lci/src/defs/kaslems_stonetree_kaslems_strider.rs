use crate::helpers::*;
use crate::ids::KASLEMS_STONETREE_KASLEMS_STRIDER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Kaslem's Stonetree: When this artifact enters, look at the top six cards of your library. You may put a land card from among them onto the battlefield tapped. Put the rest on the bottom in a random order.
// Craft with Cave {5}{G} ({5}{G}, Exile this artifact, Exile a Cave you control or a Cave card from your graveyard: Return this card transformed under its owner's control. Craft only as a sorcery.)
// // Kaslem's Strider
pub fn card() -> CardDefinition {
    CardDefinition::artifact(KASLEMS_STONETREE_KASLEMS_STRIDER, "Kaslem's Stonetree", "{2}{G}")
        .with_ability(
            Ability::when_enters(Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(6),
                filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                min: 0,
                max: 1,
                destination: CardDestination::BattlefieldTapped,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            })
            .with_text("When this artifact enters, look at the top six cards of your library. You may put a land card from among them onto the battlefield tapped. Put the rest on the bottom in a random order."),
        )
        .with_ability(craft_with_subtype("Cave", "{5}{G}"))
        .with_back_face(
            CardDefinition::creature(
                KASLEMS_STONETREE_KASLEMS_STRIDER,
                "Kaslem's Strider",
                "",
                &["Golem"],
                5,
                5,
            )
            .also_type(CardType::Artifact)
            .with_color_indicator(&[Color::Green]),
        )
}
