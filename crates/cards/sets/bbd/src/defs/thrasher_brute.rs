use crate::helpers::lose;
use crate::ids::THRASHER_BRUTE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Thrasher Brute: Whenever this creature or another Warrior your team controls enters, target opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THRASHER_BRUTE,
        "Thrasher Brute",
        "{3}{B}",
        &["Orc", "Warrior"],
        4,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::attached_self(),
                ObjectFilter::permanent().subtype("Warrior").you_control(),
            ])),
            vec![TargetSpec::opponent()],
            Effect::seq(vec![lose(1, PlayerRef::Target(0)), Effect::gain_life(1)]),
        )
        .with_text("Whenever this creature or another Warrior your team controls enters, target opponent loses 1 life and you gain 1 life."),
    )
}
