use crate::helpers::*;
use crate::ids::CAULDRON_OF_ESSENCE;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cauldron of Essence: Whenever a creature you control dies, each opponent loses 1 life and you gain 1 life.
// {1}{B}{G}, {T}, Sacrifice a creature: Return target creature card from your graveyard to the battlefield. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CAULDRON_OF_ESSENCE, "Cauldron of Essence", "{1}{B}{G}")
        .with_ability(
            Ability::triggered(Trigger::dies(creatures_you_control()), vec![], drain(1))
                .with_text("Whenever a creature you control dies, each opponent loses 1 life and you gain 1 life."),
        )
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{1}{B}{G}"), Cost::Tap, Cost::SacrificeMatching(creatures_you_control())],
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard().with_type(Creature).you_control())],
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
            )
            .with_text("{1}{B}{G}, {T}, Sacrifice a creature: Return target creature card from your graveyard to the battlefield. Activate only as a sorcery."),
        )
}
