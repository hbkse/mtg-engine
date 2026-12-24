use crate::helpers::*;
use crate::ids::CALLOUS_DECEIVER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;

// Callous Deceiver: {1}: Look at the top card of your library.
// {2}: Reveal the top card of your library. If it's a land card, this creature gets +1/+0 and gains flying until end of turn. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CALLOUS_DECEIVER, "Callous Deceiver", "{2}{U}", &["Spirit"], 1, 3)
.with_ability(deceiver_look())
.with_ability(deceiver(Effect::seq(vec![Effect::pump_self(1, 0), Effect::gain_keyword(Objects::This, Keyword::Flying)]), "{2}: Reveal the top card of your library. If it's a land card, this creature gets +1/+0 and gains flying until end of turn. Activate only once each turn."))
}
