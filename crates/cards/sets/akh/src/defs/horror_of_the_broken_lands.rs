use crate::ids::HORROR_OF_THE_BROKEN_LANDS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Horror of the Broken Lands: Whenever you cycle or discard another card, this creature gets +2/+1 until end of turn.
// Cycling {B} ({B}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(HORROR_OF_THE_BROKEN_LANDS, "Horror of the Broken Lands", "{4}{B}", &["Horror"], 4, 4).with_ability(
        Ability::triggered(
            Trigger::discards(Who::You),
            vec![],
            Effect::pump_self(2, 1),
        )
        .with_text("Whenever you cycle or discard another card, this creature gets +2/+1 until end of turn."),
    ).with_ability(Ability::cycling("{B}"))
}
