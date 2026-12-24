use crate::ids::DAMNABLE_PACT;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Damnable Pact: Target player draws X cards and loses X life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DAMNABLE_PACT, "Damnable Pact", "{X}{B}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::DrawCards {
                player: PlayerRef::Target(0),
                count: Amount::X,
            },
            Effect::LoseLife {
                player: PlayerRef::Target(0),
                amount: Amount::X,
            },
        ]),
    )
}
