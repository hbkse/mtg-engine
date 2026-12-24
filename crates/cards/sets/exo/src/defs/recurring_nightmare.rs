use crate::helpers::*;
use crate::ids::RECURRING_NIGHTMARE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Recurring Nightmare: Sacrifice a creature, Return this enchantment to its owner's hand: Return target creature card from your graveyard to the battlefield. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(RECURRING_NIGHTMARE, "Recurring Nightmare", "{2}{B}").with_ability(
        Ability::activated_sorcery(
            vec![
                Cost::SacrificeMatching(ObjectFilter::creature()),
                Cost::ReturnThisToHand,
            ],
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        )
        .with_text("Sacrifice a creature, Return this enchantment to its owner's hand: Return target creature card from your graveyard to the battlefield. Activate only as a sorcery."),
    )
}
