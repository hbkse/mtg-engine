use crate::helpers::*;
use crate::ids::QUICKSILVER_BRASH_BLUR;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Quicksilver, Brash Blur: If Quicksilver, Brash Blur is in your opening hand, you may begin the game with him on the battlefield.
// Haste
// Power-up — {4}{R}: Put a +1/+1 counter and a double strike counter on Quicksilver. (Activate each power-up ability only once. Reduce the cost by his mana cost if he entered this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QUICKSILVER_BRASH_BLUR,
        "Quicksilver, Brash Blur",
        "{R}",
        &["Mutant", "Hero"],
        1,
        1,
    )
    .legendary()
    .with_ability(Ability::Static(
        StaticAbility::may_begin_game_on_battlefield(),
    ))
    .with_keywords(&[Haste])
    .with_ability(
        Ability::power_up(
            vec![Cost::Mana(cost("{4}{R}"))],
            vec![],
            Effect::seq(vec![
                Effect::plus_one_counters_on_self(1),
                put_counters(Objects::This, named("double strike"), 1),
            ]),
        )
        .with_text(
            "Power-up — {4}{R}: Put a +1/+1 counter and a double strike counter on Quicksilver.",
        ),
    )
}
