use crate::helpers::*;
use crate::ids::SOPHIA_DOGGED_DETECTIVE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Sophia, Dogged Detective: When Sophia enters, create Tiny, a legendary 2/2 green Dog Detective creature token with trample.
// {1}, Sacrifice an artifact token: Put a +1/+1 counter on each Dog you control.
// Whenever a Dog you control deals combat damage to a player, create a Food token, then investigate.
pub fn card() -> CardDefinition {
    let dogs = || ObjectFilter::permanent().subtype("Dog").you_control();
    CardDefinition::creature(
        SOPHIA_DOGGED_DETECTIVE,
        "Sophia, Dogged Detective",
        "{1}{G}{W}{U}",
        &["Human", "Detective"],
        3,
        4,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("mkc", token_ids::TINY), 1)).with_text(
            "When Sophia enters, create Tiny, a legendary 2/2 green Dog Detective creature token with trample.",
        ),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}"),
                Cost::SacrificeMatching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .token(true)
                        .you_control(),
                ),
            ],
            vec![],
            plus_one_counter(Objects::Matching(dogs())),
        )
        .with_text("{1}, Sacrifice an artifact token: Put a +1/+1 counter on each Dog you control."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(dogs(), Some(true), DamageRecipient::Player(Who::Any)),
            vec![],
            Effect::seq(vec![create_food(), Effect::investigate()]),
        )
        .with_text("Whenever a Dog you control deals combat damage to a player, create a Food token, then investigate."),
    )
}
