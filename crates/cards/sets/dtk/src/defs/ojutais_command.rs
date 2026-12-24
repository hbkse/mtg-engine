use crate::helpers::*;
use crate::ids::OJUTAIS_COMMAND;

use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ojutai's Command: Choose two —
// • Return target creature card with mana value 2 or less from your graveyard to the battlefield.
// • You gain 4 life.
// • Counter target creature spell.
// • Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(OJUTAIS_COMMAND, "Ojutai's Command", "{2}{W}{U}").modal_choose(
        2,
        false,
        vec![
            (
                vec![TargetSpec::object(
                    creature_card_in_your_graveyard().max_mana_value(2),
                )],
                Effect::put_onto_battlefield(Objects::Target(0)),
            ),
            (vec![], Effect::gain_life(4)),
            (vec![TargetSpec::creature_spell()], Effect::counter(0)),
            (vec![], Effect::draw(1)),
        ],
    )
}
