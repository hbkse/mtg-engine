use crate::ids::DROMOKA_THE_ETERNAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dromoka, the Eternal: Flying
// Whenever a Dragon you control attacks, bolster 2. (Choose a creature with the least toughness among creatures you control and put two +1/+1 counters on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DROMOKA_THE_ETERNAL,
        "Dromoka, the Eternal",
        "{3}{G}{W}",
        &["Dragon"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::creature().subtype("Dragon").you_control()),
            vec![],
            Effect::bolster(Amount::Fixed(2)),
        )
        .with_text("Whenever a Dragon you control attacks, bolster 2."),
    )
}
