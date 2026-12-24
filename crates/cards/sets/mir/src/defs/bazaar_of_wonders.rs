use crate::helpers::*;
use crate::ids::BAZAAR_OF_WONDERS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Bazaar of Wonders: When this enchantment enters, exile all graveyards.
// Whenever a player casts a spell, counter it if a card with the same name is in a graveyard or a nontoken permanent with the same name is on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BAZAAR_OF_WONDERS, "Bazaar of Wonders", "{3}{U}{U}")
        .with_supertype(Supertype::World)
        .with_ability(
            Ability::when_enters(Effect::exile(Objects::Matching(
                ObjectFilter::card_in_graveyard(),
            )))
            .with_text("When this enchantment enters, exile all graveyards."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::Any, ObjectFilter::spell()),
                vec![],
                Effect::when(
                    Condition::Any(vec![
                        one_exists(
                            ObjectFilter::card_in_graveyard().same_name_as(Objects::Triggering),
                        ),
                        one_exists(
                            ObjectFilter::permanent()
                                .token(false)
                                .same_name_as(Objects::Triggering),
                        ),
                    ]),
                    Effect::counter(Objects::Triggering),
                ),
            )
            .with_text("Whenever a player casts a spell, counter it if a card with the same name is in a graveyard or a nontoken permanent with the same name is on the battlefield."),
        )
}
