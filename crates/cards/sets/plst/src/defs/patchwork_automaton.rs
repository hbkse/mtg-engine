use crate::ids::PATCHWORK_AUTOMATON;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Patchwork Automaton: Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)
// Whenever you cast an artifact spell, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PATCHWORK_AUTOMATON,
        "Patchwork Automaton",
        "{2}",
        &["Construct"],
        1,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().with_type(CardType::Artifact)),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever you cast an artifact spell, put a +1/+1 counter on this creature."),
    )
}
