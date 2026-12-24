use crate::ids::LLANOWAR_AUGUR;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Llanowar Augur: Sacrifice this creature: Target creature gets +3/+3 and gains trample until end of turn. Activate only during your upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LLANOWAR_AUGUR,
        "Llanowar Augur",
        "{G}",
        &["Elf", "Shaman"],
        0,
        3,
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::All(vec![
                Condition::YourTurn,
                Condition::DuringStep(Step::Upkeep),
            ])),
            ..ActivatedAbility::new(
                vec![Cost::SacrificeThis],
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    Effect::pump(0, 3, 3),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
                ]),
            )
        })
        .with_text("Sacrifice this creature: Target creature gets +3/+3 and gains trample until end of turn. Activate only during your upkeep."),
    )
}
