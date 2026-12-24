use crate::helpers::*;
use crate::ids::CUNNING_BREEZEDANCER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Cunning Breezedancer: Flying
// Whenever you cast a noncreature spell, this creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CUNNING_BREEZEDANCER,
        "Cunning Breezedancer",
        "{4}{W}{U}",
        &["Dragon"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(noncreature_spell()),
            vec![],
            Effect::pump_self(2, 2),
        )
        .with_text(
            "Whenever you cast a noncreature spell, this creature gets +2/+2 until end of turn.",
        ),
    )
}
