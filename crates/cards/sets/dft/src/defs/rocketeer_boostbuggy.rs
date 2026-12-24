use crate::helpers::*;
use crate::ids::ROCKETEER_BOOSTBUGGY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Rocketeer Boostbuggy: Whenever this Vehicle attacks, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
// Exhaust — {3}: This Vehicle becomes an artifact creature. Put a +1/+1 counter on it. (Activate each exhaust ability only once.)
// Crew 1
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ROCKETEER_BOOSTBUGGY, "Rocketeer Boostbuggy", "{R}{G}")
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 2)
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::create_tokens(token("dft", token_ids::TREASURE), 1),
            )
            .with_text("Whenever this Vehicle attacks, create a Treasure token."),
        )
        .with_ability(
            Ability::exhaust(
                vec![Cost::Mana(cost("{3}"))],
                vec![],
                // Rule 611.2a: no duration stated, so it lasts while the
                // Vehicle stays on the battlefield.
                Effect::seq(vec![
                    becomes_artifact_creature(Objects::This, false),
                    plus_one_counter_on(Objects::This),
                ]),
                false,
            )
            .with_text("Exhaust — {3}: This Vehicle becomes an artifact creature. Put a +1/+1 counter on it."),
        )
        .with_ability(Ability::crew(1))
}
