use crate::helpers::*;
use crate::ids::DROWN_IN_DREAMS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Drown in Dreams: Choose one. If you control a commander as you cast this spell, you may choose both instead.
// • Target player draws X cards.
// • Target player mills twice X cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DROWN_IN_DREAMS, "Drown in Dreams", "{X}{2}{U}")
        .modal(vec![
            (
                vec![TargetSpec::player()],
                Effect::DrawCards {
                    player: PlayerRef::Target(0),
                    count: Amount::X,
                },
            ),
            (
                vec![TargetSpec::player()],
                Effect::Mill {
                    player: PlayerRef::Target(0),
                    count: Amount::Scaled(Box::new(Amount::X), 2),
                },
            ),
        ])
        // Rules 700.2d / 601.2b / 903.3: judged while it's being cast; anyone's
        // commander counts.
        .choosing_more_if(
            control_at_least(ObjectFilter::permanent().commander(), 1),
            1,
            2,
        )
}
