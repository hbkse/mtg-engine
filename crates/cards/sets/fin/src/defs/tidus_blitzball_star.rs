use crate::helpers::*;
use crate::ids::TIDUS_BLITZBALL_STAR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tidus, Blitzball Star: Whenever an artifact you control enters, put a +1/+1 counter on Tidus.
// Whenever Tidus attacks, tap target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TIDUS_BLITZBALL_STAR,
        "Tidus, Blitzball Star",
        "{1}{W}{U}",
        &["Human", "Warrior"],
        2,
        1,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control(),
            ),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever an artifact you control enters, put a +1/+1 counter on Tidus."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(opponents_creature())],
            mtg_engine_core::effect::Effect::Tap(Objects::Target(0)),
        )
        .with_text("Whenever Tidus attacks, tap target creature an opponent controls."),
    )
}
