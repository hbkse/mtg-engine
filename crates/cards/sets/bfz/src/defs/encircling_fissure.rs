use crate::helpers::*;
use crate::ids::ENCIRCLING_FISSURE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Encircling Fissure: Prevent all combat damage that would be dealt this turn by creatures target opponent controls.
// Awaken 2—{4}{W} (If you cast this spell for {4}{W}, also put two +1/+1 counters on target land you control and it becomes a 0/0 Elemental creature with haste. It's still a land.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(ENCIRCLING_FISSURE, "Encircling Fissure", "{2}{W}")
        .spell(
            vec![TargetSpec::opponent()],
            // Rules 615.1a / 611.2c: creatures that arrive later too. With two
            // players the target opponent is every opponent.
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Prevent {
                combat: Some(true),
                to: None,
                to_player: None,
                from: Some(opponents_creatures()),
                amount: Default::default(),
                then: None,
            })]),
        )
        .awaken(2, "{4}{W}")
}
