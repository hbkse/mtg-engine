use crate::helpers::*;
use crate::ids::STORM_OF_SOULS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};

// Storm of Souls: Return all creature cards from your graveyard to the battlefield. Each of them is a 1/1 Spirit with flying in addition to its other types. Exile Storm of Souls.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STORM_OF_SOULS, "Storm of Souls", "{4}{W}{W}").spell(
        vec![],
        Effect::seq(vec![
            // Rule 611.2e: they are 1/1 Spirits with flying as they enter.
            Effect::EntersWith {
                what: Objects::Matching(creature_card_in_your_graveyard()),
                changes: CharacteristicChanges {
                    add_subtypes: strings(&["Spirit"]),
                    set_base_pt: Some((1, 1)),
                    add_abilities: vec![Ability::Keyword(Keyword::Flying)],
                    ..Default::default()
                },
            },
            Effect::PutOntoBattlefield {
                what: Objects::Matching(creature_card_in_your_graveyard()),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
            // Rule 608.2n: exiled as it finishes resolving.
            Effect::exile(Objects::This),
        ]),
    )
}
