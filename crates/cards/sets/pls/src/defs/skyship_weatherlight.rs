use crate::helpers::*;
use crate::ids::SKYSHIP_WEATHERLIGHT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Skyship Weatherlight: When Skyship Weatherlight enters, search your library for any number of artifact and/or creature cards, exile them, then shuffle.
// {4}, {T}: Choose a card at random that was exiled with Skyship Weatherlight. Put that card into its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SKYSHIP_WEATHERLIGHT, "Skyship Weatherlight", "{4}")
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                // Rule 607.2a: linked to the ability that returns them.
                Effect::search_library(
                    ObjectFilter::card_in_library()
                        .any_type(&[CardType::Artifact, CardType::Creature]),
                    u32::MAX,
                    CardDestination::ExileWithSource,
                ),
            )
            .with_text("When Skyship Weatherlight enters, search your library for any number of artifact and/or creature cards, exile them, then shuffle."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{4}"), Cost::Tap],
                vec![],
                Effect::seq(vec![
                    Effect::ChooseAtRandom {
                        among: Objects::ExiledWithThis,
                        filter: ObjectFilter::card_in_exile(),
                        count: 1,
                    }.named("chosen"),
                    Effect::ReturnToHand(Objects::named("chosen")),
                ]),
            )
            .with_text("{4}, {T}: Choose a card at random that was exiled with Skyship Weatherlight. Put that card into its owner's hand."),
        )
}
