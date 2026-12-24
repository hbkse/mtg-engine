use crate::ids::WEED_STRANGLE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Weed Strangle: Destroy target creature. Clash with an opponent. If you win, you gain life equal to that creature's toughness. (Each clashing player reveals the top card of their library, then puts that card on their choice of the top or bottom. A player wins if their card had a greater mana value.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WEED_STRANGLE, "Weed Strangle", "{3}{B}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::clash(),
            // Its toughness as it last existed on the battlefield (608.2h).
            Effect::when(
                Condition::won_clash(),
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::Toughness,
                    },
                },
            ),
        ]),
    )
}
