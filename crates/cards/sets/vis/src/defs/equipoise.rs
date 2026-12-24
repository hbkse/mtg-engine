use crate::helpers::*;
use crate::ids::EQUIPOISE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Equipoise: At the beginning of your upkeep, for each land target player controls in excess of the number you control, choose a land that player controls, then the chosen permanents phase out. Repeat this process for artifacts and creatures. (While they're phased out, they're treated as though they don't exist. They phase in before that player untaps during their next untap step.)
pub fn card() -> CardDefinition {
    let phase_out = |t: CardType| {
        let theirs = || {
            ObjectFilter::permanent()
                .with_type(t)
                .controlled_by_target(0)
        };
        let excess = Amount::at_least_zero(Amount::Minus(
            Box::new(count(theirs())),
            Box::new(count(ObjectFilter::permanent().with_type(t).you_control())),
        ));
        [
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: theirs(),
                count: excess,
                add_to_chosen: false,
                per_type: false,
                up_to: false,
                together: vec![],
            }
            .named("chosen"),
            Effect::PhaseOut {
                what: Objects::named("chosen"),
                cant_phase_in: None,
            },
        ]
    };
    CardDefinition::enchantment(EQUIPOISE, "Equipoise", "{2}{W}").with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![TargetSpec::player()],
            Effect::seq(
                [CardType::Land, CardType::Artifact, CardType::Creature]
                    .into_iter()
                    .flat_map(phase_out)
                    .collect(),
            ),
        )
        .with_text("At the beginning of your upkeep, for each land target player controls in excess of the number you control, choose a land that player controls, then the chosen permanents phase out. Repeat this process for artifacts and creatures."),
    )
}
