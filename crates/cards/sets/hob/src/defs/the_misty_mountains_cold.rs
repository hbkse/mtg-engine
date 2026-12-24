use crate::helpers::*;
use crate::ids::THE_MISTY_MOUNTAINS_COLD;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// The Misty Mountains Cold: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
// I, II, III, IV — Create a Treasure token. Then if you control four or more Treasures, sacrifice this Saga. If you do, create a 6/6 red Dragon creature token with flying. (A Treasure token is an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::saga(
        THE_MISTY_MOUNTAINS_COLD,
        "The Misty Mountains Cold",
        "{2}{R}",
    )
    .with_ability(
        Ability::chapter(
            &[1, 2, 3, 4],
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("hob", token_ids::TREASURE), 1),
                Effect::when(
                    control_at_least(ObjectFilter::permanent().subtype("Treasure"), 4),
                    Effect::seq(vec![
                        Effect::sacrifice(Objects::This),
                        Effect::when(
                            Condition::YouSacrificedThisWay,
                            Effect::create_tokens(token("hob", token_ids::DRAGON_6_6_RED), 1),
                        ),
                    ]),
                ),
            ]),
        )
        .with_text("I, II, III, IV — Create a Treasure token. Then if you control four or more Treasures, sacrifice this Saga. If you do, create a 6/6 red Dragon creature token with flying."),
    )
}
