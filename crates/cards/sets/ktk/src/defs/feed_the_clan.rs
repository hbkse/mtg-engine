use crate::helpers::*;
use crate::ids::FEED_THE_CLAN;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Feed the Clan: You gain 5 life.
// Ferocious — You gain 10 life instead if you control a creature with power 4 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FEED_THE_CLAN, "Feed the Clan", "{1}{G}").spell(
        vec![],
        Effect::if_else(ferocious(), Effect::gain_life(10), Effect::gain_life(5)),
    )
}
