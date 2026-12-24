use crate::ids::WEATHERLIGHT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Weatherlight: Flying
// Whenever Weatherlight deals combat damage to a player, look at the top five cards of your library. You may reveal a historic card from among them and put it into your hand. Put the rest on the bottom of your library in a random order. (Artifacts, legendaries, and Sagas are historic.)
// Crew 3
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WEATHERLIGHT, "Weatherlight", "{4}")
        .legendary()
        .with_subtypes(&["Vehicle"])
        .with_pt(4, 5)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                mtg_engine_core::ability::Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(5),
                    filter: ObjectFilter::card_in_library().historic(),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    together: vec![],
                },
            )
            .with_text("Whenever Weatherlight deals combat damage to a player, look at the top five cards of your library. You may reveal a historic card from among them and put it into your hand. Put the rest on the bottom of your library in a random order."),
        )
        .with_ability(Ability::crew(3))
}
