use crate::ids::CHILD_OF_THORNS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Child of Thorns: Sacrifice this creature: Target creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CHILD_OF_THORNS, "Child of Thorns", "{G}", &["Spirit"], 1, 1)
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeThis],
                vec![TargetSpec::creature()],
                Effect::pump(0, 1, 1),
            )
            .with_text("Sacrifice this creature: Target creature gets +1/+1 until end of turn."),
        )
}
