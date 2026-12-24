use crate::ids::VIRIDIAN_CORRUPTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Viridian Corrupter: Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)
// When this creature enters, destroy target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIRIDIAN_CORRUPTER,
        "Viridian Corrupter",
        "{1}{G}{G}",
        &["Phyrexian", "Elf", "Shaman"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Infect])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this creature enters, destroy target artifact."),
    )
}
