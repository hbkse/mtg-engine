use crate::helpers::*;
use crate::ids::IMPERIOUS_MINDBREAKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};

// Imperious Mindbreaker: Soulbond (You may pair this creature with another unpaired creature when either enters. They remain paired for as long as you control both of them.)
// As long as Imperious Mindbreaker is paired with another creature, each of those creatures has "Whenever this creature attacks, each opponent mills cards equal to its toughness."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IMPERIOUS_MINDBREAKER,
        "Imperious Mindbreaker",
        "{1}{U}{U}",
        &["Human", "Wizard"],
        1,
        4,
    )
    .soulbond()
    .with_ability(Ability::paired_creatures_have(
        Ability::when_attacks(Effect::Mill {
            player: PlayerRef::EachOpponent,
            count: Amount::Quantity {
                of: Objects::This,
                what: Quantity::Toughness,
            },
        })
        .with_text(
            "Whenever this creature attacks, each opponent mills cards equal to its toughness.",
        ),
    ))
}
