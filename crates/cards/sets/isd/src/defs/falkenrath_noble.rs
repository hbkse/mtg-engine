use crate::helpers::*;
use crate::ids::FALKENRATH_NOBLE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Falkenrath Noble: Flying
// Whenever this creature or another creature dies, target player loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FALKENRATH_NOBLE, "Falkenrath Noble", "{3}{B}", &["Vampire", "Noble"], 2, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::dies(this_or(ObjectFilter::creature())),
                vec![TargetSpec::player()],
                Effect::seq(vec![lose(1, PlayerRef::Target(0)), Effect::gain_life(1)]),
            )
            .with_text("Whenever this creature or another creature dies, target player loses 1 life and you gain 1 life."),
        )
}
