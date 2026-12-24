use crate::helpers::*;
use crate::ids::MAKE_IT_SO;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Make It So: Choose one —
// • Untap target permanent you control. Target player draws two cards.
// • Create a 1/1 red Officer creature token and draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MAKE_IT_SO, "Make It So", "{3}{U}").modal(vec![
        (
            vec![TargetSpec::permanent().you_control(), TargetSpec::player()],
            Effect::seq(vec![
                Effect::Untap(Objects::Target(0)),
                Effect::DrawCards {
                    player: PlayerRef::Target(1),
                    count: Amount::Fixed(2),
                },
            ]),
        ),
        (
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("trk", token_ids::OFFICER), 1),
                Effect::draw(2),
            ]),
        ),
    ])
}
