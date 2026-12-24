use crate::ids::BROKEN_AMBITIONS;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Broken Ambitions: Counter target spell unless its controller pays {X}. Clash with an opponent. If you win, that spell's controller mills four cards. (Each clashing player reveals the top card of their library, then puts that card on their choice of the top or bottom. A player wins if their card had a greater mana value.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(BROKEN_AMBITIONS, "Broken Ambitions", "{X}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: ResolutionCost::ManaAmount { amount: Amount::X },
                then: None,
                otherwise: Some(Box::new(Effect::counter(0))),
            },
            // The clash happens whether or not the spell was countered.
            Effect::clash(),
            Effect::when(
                Condition::won_clash(),
                Effect::Mill {
                    player: PlayerRef::ControllerOfTarget(0),
                    count: Amount::Fixed(4),
                },
            ),
        ]),
    )
}
