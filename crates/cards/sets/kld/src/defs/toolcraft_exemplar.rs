use crate::helpers::*;
use crate::ids::TOOLCRAFT_EXEMPLAR;
use mtg_engine_core::ability::{Ability, Keyword::FirstStrike, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Toolcraft Exemplar: At the beginning of combat on your turn, if you control an artifact, this creature gets +2/+1 until end of turn. If you control three or more artifacts, it also gains first strike until end of turn.
pub fn card() -> CardDefinition {
    let artifacts = || ObjectFilter::permanent().with_type(CardType::Artifact);
    CardDefinition::creature(
        TOOLCRAFT_EXEMPLAR,
        "Toolcraft Exemplar",
        "{W}",
        &["Dwarf", "Artificer"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            control_at_least(artifacts(), 1),
            vec![],
            Effect::seq(vec![
                Effect::pump_self(2, 1),
                Effect::when(
                    control_at_least(artifacts(), 3),
                    Effect::gain_keyword(Objects::This, FirstStrike),
                ),
            ]),
        )
        .with_text("At the beginning of combat on your turn, if you control an artifact, this creature gets +2/+1 until end of turn. If you control three or more artifacts, it also gains first strike until end of turn."),
    )
}
