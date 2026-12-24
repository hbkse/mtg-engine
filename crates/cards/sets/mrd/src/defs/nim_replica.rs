use crate::helpers::*;
use crate::ids::NIM_REPLICA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Nim Replica: {2}{B}, Sacrifice this creature: Target creature gets -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NIM_REPLICA, "Nim Replica", "{3}", &["Zombie"], 3, 1)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![mana("{2}{B}"), Cost::SacrificeThis],
                vec![TargetSpec::creature()],
                Effect::pump(0, -1, -1),
            )
            .with_text(
                "{2}{B}, Sacrifice this creature: Target creature gets -1/-1 until end of turn.",
            ),
        )
}
