use crate::helpers::*;
use crate::ids::CONSULT_THE_NECROSAGES;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Consult the Necrosages: Choose one —
// • Target player draws two cards.
// • Target player discards two cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        CONSULT_THE_NECROSAGES,
        "Consult the Necrosages",
        "{1}{U}{B}",
    )
    .modal(vec![
        (
            vec![TargetSpec::player()],
            Effect::DrawCards {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(2),
            },
        ),
        (
            vec![TargetSpec::player()],
            discard_for(2, PlayerRef::Target(0)),
        ),
    ])
}
