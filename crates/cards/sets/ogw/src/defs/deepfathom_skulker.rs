use crate::helpers::*;
use crate::ids::DEEPFATHOM_SKULKER;
use mtg_engine_core::ability::{Ability, DamageRecipient, Restriction, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Deepfathom Skulker: Devoid (This card has no color.)
// Whenever a creature you control deals combat damage to a player, you may draw a card.
// {3}{C}: Target creature can't be blocked this turn. ({C} represents colorless mana.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEEPFATHOM_SKULKER,
        "Deepfathom Skulker",
        "{5}{U}",
        &["Eldrazi"],
        4,
        4,
    )
    .devoid()
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                creatures_you_control(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(1)),
            },
        )
        .with_text(
            "Whenever a creature you control deals combat damage to a player, you may draw a card.",
        ),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{C}")],
            vec![TargetSpec::object(ObjectFilter::creature())],
            Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
        )
        .with_text(
            "{3}{C}: Target creature can't be blocked this turn. ({C} represents colorless mana.)",
        ),
    )
}
