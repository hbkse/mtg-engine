use crate::helpers::*;
use crate::ids::PUPPET_CONJURER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Puppet Conjurer: {U}, {T}: Create a 0/1 blue Homunculus artifact creature token.
// At the beginning of your upkeep, sacrifice a Homunculus.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PUPPET_CONJURER,
        "Puppet Conjurer",
        "{1}{B}",
        &["Human", "Wizard"],
        1,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![mana("{U}"), Cost::Tap],
            vec![],
            Effect::create_tokens(token("ala", token_ids::HOMUNCULUS_0_1_BLUE), 1),
        )
        .with_text("{U}, {T}: Create a 0/1 blue Homunculus artifact creature token."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::Controller,
                filter: ObjectFilter::permanent().subtype("Homunculus"),
                count: Amount::Fixed(1),
            },
        )
        .with_text("At the beginning of your upkeep, sacrifice a Homunculus."),
    )
}
