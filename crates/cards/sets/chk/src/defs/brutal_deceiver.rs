use crate::helpers::*;
use crate::ids::BRUTAL_DECEIVER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;

// Brutal Deceiver: {1}: Look at the top card of your library.
// {2}: Reveal the top card of your library. If it's a land card, this creature gets +1/+0 and gains first strike until end of turn. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BRUTAL_DECEIVER, "Brutal Deceiver", "{2}{R}", &["Spirit"], 2, 2)
.with_ability(deceiver_look())
.with_ability(deceiver(Effect::seq(vec![Effect::pump_self(1, 0), Effect::gain_keyword(Objects::This, Keyword::FirstStrike)]), "{2}: Reveal the top card of your library. If it's a land card, this creature gets +1/+0 and gains first strike until end of turn. Activate only once each turn."))
}
