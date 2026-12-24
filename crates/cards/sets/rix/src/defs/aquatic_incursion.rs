use crate::helpers::*;
use crate::ids::AQUATIC_INCURSION;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Aquatic Incursion: When this enchantment enters, create two 1/1 blue Merfolk creature tokens with hexproof. (They can't be the targets of spells or abilities your opponents control.)
// {3}{U}: Target Merfolk can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(AQUATIC_INCURSION, "Aquatic Incursion", "{3}{U}")
        .with_ability(
            Ability::when_enters(Effect::create_tokens(
                token("rix", token_ids::MERFOLK_1_1_BLUE_HEXPROOF),
                2,
            ))
            .with_text("When this enchantment enters, create two 1/1 blue Merfolk creature tokens with hexproof."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{3}{U}")],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().subtype("Merfolk"),
                )],
                Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
            )
            .with_text("{3}{U}: Target Merfolk can't be blocked this turn."),
        )
}
