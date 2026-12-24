use crate::helpers::*;
use crate::ids::HARSH_DECEIVER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;

// Harsh Deceiver: {1}: Look at the top card of your library.
// {2}: Reveal the top card of your library. If it's a land card, untap this creature and it gets +1/+1 until end of turn. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HARSH_DECEIVER, "Harsh Deceiver", "{3}{W}", &["Spirit"], 1, 4)
.with_ability(deceiver_look())
.with_ability(deceiver(Effect::seq(vec![Effect::Untap(Objects::This), Effect::pump_self(1, 1)]), "{2}: Reveal the top card of your library. If it's a land card, untap this creature and it gets +1/+1 until end of turn. Activate only once each turn."))
}
