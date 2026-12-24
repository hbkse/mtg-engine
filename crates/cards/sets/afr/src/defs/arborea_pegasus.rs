use crate::ids::ARBOREA_PEGASUS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Arborea Pegasus: Flying
// When this creature enters, target creature gets +1/+1 and gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ARBOREA_PEGASUS, "Arborea Pegasus", "{3}{W}", &["Pegasus"], 2, 3)
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::triggered(
        Trigger::this_enters(),
        vec![TargetSpec::creature()],
        Effect::seq(vec![Effect::pump(0, 1, 1), Effect::gain_keyword(Objects::Target(0), Keyword::Flying)]),
    )
    .with_text("When this creature enters, target creature gets +1/+1 and gains flying until end of turn."))
}
