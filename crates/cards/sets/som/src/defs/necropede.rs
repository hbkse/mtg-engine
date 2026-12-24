use crate::helpers::*;
use crate::ids::NECROPEDE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Necropede: Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)
// When this creature dies, you may put a -1/-1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NECROPEDE,
        "Necropede",
        "{2}",
        &["Phyrexian", "Insect"],
        1,
        1,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Infect])
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::creature()],
            Effect::Optional {
                effect: Box::new(put_counters(
                    Objects::Target(0),
                    CounterKind::MinusOneMinusOne,
                    1,
                )),
            },
        )
        .with_text("When this creature dies, you may put a -1/-1 counter on target creature."),
    )
}
