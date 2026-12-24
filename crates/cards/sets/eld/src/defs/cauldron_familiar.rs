use crate::helpers::*;
use crate::ids::CAULDRON_FAMILIAR;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Cauldron Familiar: When this creature enters, each opponent loses 1 life and you gain 1 life.
// Sacrifice a Food: Return this card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAULDRON_FAMILIAR,
        "Cauldron Familiar",
        "{B}",
        &["Cat"],
        1,
        1,
    )
    .with_ability(
        Ability::when_enters(drain(1)).with_text(
            "When this creature enters, each opponent loses 1 life and you gain 1 life.",
        ),
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            from_graveyard: true,
            ..ActivatedAbility::new(
                vec![Cost::SacrificeMatching(
                    ObjectFilter::permanent().subtype("Food").you_control(),
                )],
                vec![],
                Effect::PutOntoBattlefield {
                    what: Objects::This,
                    owner_controls: false,
                    tapped: false,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                },
            )
        })
        .with_text("Sacrifice a Food: Return this card from your graveyard to the battlefield."),
    )
}
