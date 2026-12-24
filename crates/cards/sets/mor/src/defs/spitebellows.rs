use crate::ids::SPITEBELLOWS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Spitebellows: When this creature leaves the battlefield, it deals 6 damage to target creature.
// Evoke {1}{R}{R} (You may cast this spell for its evoke cost. If you do, it's sacrificed when it enters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SPITEBELLOWS, "Spitebellows", "{5}{R}", &["Elemental"], 6, 1)
        .with_ability(
            Ability::triggered(
                Trigger::this_leaves(),
                vec![TargetSpec::creature()],
                Effect::damage(6, 0),
            )
            .with_text(
                "When this creature leaves the battlefield, it deals 6 damage to target creature.",
            ),
        )
        .evoke("{1}{R}{R}")
}
