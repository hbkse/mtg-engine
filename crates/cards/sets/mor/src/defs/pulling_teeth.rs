use crate::ids::PULLING_TEETH;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Pulling Teeth: Clash with an opponent. If you win, target player discards two cards. Otherwise, that player discards a card. (Each clashing player reveals the top card of their library, then puts that card on their choice of the top or bottom. A player wins if their card had a greater mana value.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PULLING_TEETH, "Pulling Teeth", "{1}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::clash(),
            Effect::if_else(
                Condition::won_clash(),
                Effect::Discard {
                    player: PlayerRef::Target(0),
                    count: Some(Amount::Fixed(2)),
                },
                Effect::Discard {
                    player: PlayerRef::Target(0),
                    count: Some(Amount::Fixed(1)),
                },
            ),
        ]),
    )
}
