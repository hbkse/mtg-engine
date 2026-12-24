use crate::helpers::*;
use crate::ids::OMINOUS_SEAS;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Ominous Seas: Whenever you draw a card, put a foreshadow counter on this enchantment.
// Remove eight foreshadow counters from this enchantment: Create an 8/8 blue Kraken creature token.
// Cycling {2}
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(OMINOUS_SEAS, "Ominous Seas", "{1}{U}")
        .with_ability(Ability::triggered(Trigger::draws(Who::You, None), vec![], put_counters(Objects::This, named("foreshadow"), 1)).with_text("Whenever you draw a card, put a foreshadow counter on this enchantment."))
        .with_ability(Ability::activated(
        vec![Cost::RemoveCounters { counter: named("foreshadow"), count: 8 }],
        vec![],
        Effect::create_tokens(token("iko", token_ids::KRAKEN_8_8_BLUE), 1),
    )
    .with_text("Remove eight foreshadow counters from this enchantment: Create an 8/8 blue Kraken creature token."))
    .with_ability(Ability::cycling("{2}"))
}
