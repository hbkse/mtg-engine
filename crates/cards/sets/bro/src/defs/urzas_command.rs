use crate::helpers::*;
use crate::ids::URZAS_COMMAND;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};

// Urza's Command: Choose two —
// • Creatures you don't control get -2/-0 until end of turn.
// • Create a tapped Powerstone token. (It's an artifact with "{T}: Add {C}. This mana can't be spent to cast a nonartifact spell.")
// • Create a tapped 0/0 colorless Construct artifact creature token with "This token gets +1/+1 for each artifact you control."
// • Scry 1, then draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(URZAS_COMMAND, "Urza's Command", "{2}{U}{U}").modal_choose(
        2,
        false,
        vec![
            (vec![], pump_all(opponents_creatures(), Amount::Fixed(-2))),
            (vec![], create_powerstones(1)),
            (
                vec![],
                Effect::create_tokens(token("bro", token_ids::CONSTRUCT_0_0_COLORLESS), 1).tapped(),
            ),
            (vec![], Effect::seq(vec![Effect::scry(1), Effect::draw(1)])),
        ],
    )
}
