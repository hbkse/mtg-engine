use crate::ids::MAW_OF_THE_MIRE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Maw of the Mire: Destroy target land. You gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MAW_OF_THE_MIRE, "Maw of the Mire", "{4}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Land),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::gain_life(4),
        ]),
    )
}
