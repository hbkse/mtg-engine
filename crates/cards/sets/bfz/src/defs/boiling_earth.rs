use crate::helpers::*;
use crate::ids::BOILING_EARTH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};

// Boiling Earth: Boiling Earth deals 1 damage to each creature your opponents control.
// Awaken 4—{6}{R} (If you cast this spell for {6}{R}, also put four +1/+1 counters on target land you control and it becomes a 0/0 Elemental creature with haste. It's still a land.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BOILING_EARTH, "Boiling Earth", "{1}{R}")
        .spell(
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(opponents_creatures()),
                amount: Amount::Fixed(1),
            },
        )
        .awaken(4, "{6}{R}")
}
