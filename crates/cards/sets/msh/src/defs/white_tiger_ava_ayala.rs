use crate::helpers::*;
use crate::ids::WHITE_TIGER_AVA_AYALA;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// White Tiger, Ava Ayala: Power-up — {5}{G}: Put a +1/+1 counter on White Tiger and create The Tiger God, a legendary 4/4 green Cat God creature token with "The Tiger God can't be blocked by more than one creature." (Activate each power-up ability only once. Reduce the cost by her mana cost if she entered this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WHITE_TIGER_AVA_AYALA,
        "White Tiger, Ava Ayala",
        "{1}{G}",
        &["Human", "Hero"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::power_up(
            vec![mana("{5}{G}")],
            vec![],
            Effect::seq(vec![
                Effect::plus_one_counters_on_self(1),
                Effect::create_tokens(token("msh", token_ids::THE_TIGER_GOD), 1),
            ]),
        )
        .with_text("Power-up — {5}{G}: Put a +1/+1 counter on White Tiger and create The Tiger God, a legendary 4/4 green Cat God creature token with \"The Tiger God can't be blocked by more than one creature.\""),
    )
}
