use crate::helpers::*;
use crate::ids::SYNOD_CENTURION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;

// Synod Centurion: When you control no other artifacts, sacrifice this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SYNOD_CENTURION,
        "Synod Centurion",
        "{4}",
        &["Construct"],
        4,
        4,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::State(Condition::AmountEquals {
                amount: count(artifact().you_control().other()),
                n: 0,
            }),
            vec![],
            Effect::sacrifice(Objects::This),
        )
        .with_text("When you control no other artifacts, sacrifice this creature."),
    )
}
