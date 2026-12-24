use crate::helpers::*;
use crate::ids::CARESS_OF_PHYREXIA;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Caress of Phyrexia: Target player draws three cards, loses 3 life, and gets three poison counters.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CARESS_OF_PHYREXIA, "Caress of Phyrexia", "{3}{B}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::DrawCards {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(3),
            },
            lose(3, PlayerRef::Target(0)),
            Effect::poison_counters(PlayerRef::Target(0), 3),
        ]),
    )
}
