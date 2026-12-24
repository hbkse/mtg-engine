use crate::helpers::*;
use crate::ids::PET_AVENGERS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Pet Avengers: Reach
// Power-up — {6}{G}: Put a +1/+1 counter on this creature and create a 3/2 white Hero creature token with vigilance. (Activate each power-up ability only once. Reduce the cost by its mana cost if it entered this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PET_AVENGERS,
        "Pet Avengers",
        "{3}{G}",
        &["Dragon", "Cat", "Dog", "Bird", "Frog", "Hero"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::power_up(
            vec![mana("{6}{G}")],
            vec![],
            Effect::seq(vec![
                Effect::plus_one_counters_on_self(1),
                Effect::create_tokens(token("msh", token_ids::HERO_3_2_WHITE), 1),
            ]),
        )
        .with_text("Power-up — {6}{G}: Put a +1/+1 counter on this creature and create a 3/2 white Hero creature token with vigilance."),
    )
}
