use crate::helpers::*;
use crate::ids::FORMLESS_NURTURING;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Formless Nurturing: Manifest the top card of your library, then put a +1/+1 counter on it. (To manifest a card, put it onto the battlefield face down as a 2/2 creature. Turn it face up any time for its mana cost if it's a creature card.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FORMLESS_NURTURING, "Formless Nurturing", "{3}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::manifest_top(1).named("manifested"),
            plus_one_counter_on(Objects::named("manifested")),
        ]),
    )
}
