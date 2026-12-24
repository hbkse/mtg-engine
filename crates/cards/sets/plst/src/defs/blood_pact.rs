use crate::ids::BLOOD_PACT;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Blood Pact: Target player draws two cards and loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BLOOD_PACT, "Blood Pact", "{2}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::DrawCards {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(2),
            },
            Effect::LoseLife {
                player: PlayerRef::Target(0),
                amount: Amount::Fixed(2),
            },
        ]),
    )
}
