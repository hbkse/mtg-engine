use crate::helpers::*;
use crate::ids::FERAL_DECEIVER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;

// Feral Deceiver: {1}: Look at the top card of your library.
// {2}: Reveal the top card of your library. If it's a land card, this creature gets +2/+2 and gains trample until end of turn. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FERAL_DECEIVER, "Feral Deceiver", "{3}{G}", &["Spirit"], 3, 2)
.with_ability(deceiver_look())
.with_ability(deceiver(Effect::seq(vec![Effect::pump_self(2, 2), Effect::gain_keyword(Objects::This, Keyword::Trample)]), "{2}: Reveal the top card of your library. If it's a land card, this creature gets +2/+2 and gains trample until end of turn. Activate only once each turn."))
}
