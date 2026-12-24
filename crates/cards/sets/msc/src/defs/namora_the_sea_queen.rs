use crate::helpers::*;
use crate::ids::NAMORA_THE_SEA_QUEEN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Namora, the Sea Queen: Flying
// Power-up — {5}{U}: Put a +1/+1 counter on Namora. Create two 1/1 blue Merfolk creature tokens. (Activate each power-up ability only once. Reduce the cost by her mana cost if she entered this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(NAMORA_THE_SEA_QUEEN, "Namora, the Sea Queen", "{2}{U}", &["Mutant", "Merfolk", "Hero"], 2, 3)
.legendary()
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::power_up(
    vec![mana("{5}{U}")],
    vec![],
    Effect::seq(vec![
        Effect::plus_one_counters_on_self(1),
        Effect::create_tokens(token("msc", token_ids::MERFOLK_1_1_BLUE), 2),
    ]),
).with_text("Power-up — {5}{U}: Put a +1/+1 counter on Namora. Create two 1/1 blue Merfolk creature tokens."))
}
