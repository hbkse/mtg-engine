use crate::helpers::*;
use crate::ids::PULSE_OF_THE_TANGLE;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Pulse of the Tangle: Create a 3/3 green Beast creature token. Then if an opponent controls more creatures than you, return Pulse of the Tangle to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PULSE_OF_THE_TANGLE, "Pulse of the Tangle", "{1}{G}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens(token("dst", token_ids::BEAST_3_3_GREEN), 1),
            pulse(
                count(ObjectFilter::creature().opponent_controls()),
                count(creatures_you_control()),
            ),
        ]),
    )
}
