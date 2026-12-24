use crate::helpers::*;
use crate::ids::CARTOUCHE_OF_SOLIDARITY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Cartouche of Solidarity: Enchant creature you control
// When this Aura enters, create a 1/1 white Warrior creature token with vigilance.
// Enchanted creature gets +1/+1 and has first strike. (It deals combat damage before creatures without first strike.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CARTOUCHE_OF_SOLIDARITY,
        "Cartouche of Solidarity",
        "{W}",
        creatures_you_control(),
    )
    .with_subtypes(&["Aura", "Cartouche"])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::create_tokens(token("akh", token_ids::WARRIOR_1_1_WHITE_VIGILANCE), 1),
        )
        .with_text(
            "When this Aura enters, create a 1/1 white Warrior creature token with vigilance.",
        ),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(Ability::grant(
        ObjectFilter::attached(),
        Keyword::FirstStrike,
    ))
}
