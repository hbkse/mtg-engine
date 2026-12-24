use crate::helpers::*;
use crate::ids::EARTHRUMBLER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType::*;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Earthrumbler: Vigilance, trample
// Exile an artifact or creature card from your graveyard: This Vehicle becomes an artifact creature until end of turn.
// Crew 3 (Tap any number of creatures you control with total power 3 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(EARTHRUMBLER, "Earthrumbler", "{4}{G}")
        .with_subtypes(&["Vehicle"])
        .with_pt(7, 6)
        .with_keywords(&[Keyword::Vigilance, Keyword::Trample])
        .with_ability(
            Ability::activated(
                vec![Cost::ExileMatching(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .any_type(&[Artifact, Creature]),
                )],
                vec![],
                becomes_artifact_creature(Objects::This, true),
            )
            .with_text("Exile an artifact or creature card from your graveyard: This Vehicle becomes an artifact creature until end of turn."),
        )
        .with_ability(Ability::crew(3))
}
