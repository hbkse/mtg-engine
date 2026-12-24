use crate::helpers::*;
use crate::ids::VRASKAS_CONQUISTADOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vraska's Conquistador: Whenever this creature attacks or blocks, if you control a Vraska planeswalker, target opponent loses 2 life and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VRASKAS_CONQUISTADOR,
        "Vraska's Conquistador",
        "{1}{B}",
        &["Vampire", "Soldier"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::AnyOf(vec![
                Trigger::this_attacks(),
                Trigger::Blocks {
                    what: ObjectFilter::attached_self(),
                    each_creature: false,
                    blocked: None,
                },
            ]),
            you_control_one(planeswalker().subtype("Vraska")),
            vec![TargetSpec::opponent()],
            Effect::seq(vec![lose(2, PlayerRef::Target(0)), Effect::gain_life(2)]),
        )
        .with_text("Whenever this creature attacks or blocks, if you control a Vraska planeswalker, target opponent loses 2 life and you gain 2 life."),
    )
}
