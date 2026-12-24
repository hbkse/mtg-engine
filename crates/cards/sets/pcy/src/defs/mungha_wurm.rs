use crate::ids::MUNGHA_WURM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Mungha Wurm: You can't untap more than one land during your untap step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MUNGHA_WURM, "Mungha Wurm", "{2}{G}{G}", &["Wurm"], 6, 5)
        // Rule 502.3.
        .with_ability(Ability::Static(StaticAbility::UntapLimit {
            who: Who::You,
            filter: ObjectFilter::permanent().with_type(CardType::Land),
            max: 1,
        }))
}
