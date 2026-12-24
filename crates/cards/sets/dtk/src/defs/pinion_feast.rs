use crate::ids::PINION_FEAST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Pinion Feast: Destroy target creature with flying. Bolster 2. (Choose a creature with the least toughness among creatures you control and put two +1/+1 counters on it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(PINION_FEAST, "Pinion Feast", "{4}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().with_keyword(Keyword::Flying),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::bolster(Amount::Fixed(2)),
        ]),
    )
}
