use crate::helpers::*;
use crate::ids::GAZE_OF_ADAMARO;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Gaze of Adamaro: Gaze of Adamaro deals damage to target player equal to the number of cards in that player's hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GAZE_OF_ADAMARO, "Gaze of Adamaro", "{2}{R}{R}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![TargetSpec::player()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: count(ObjectFilter::card_in_hand().controlled_by_target(0)),
            },
        )
}
