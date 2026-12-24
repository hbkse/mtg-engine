use crate::helpers::*;
use crate::ids::SPIRE_SERPENT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Spire Serpent: Defender
// Metalcraft — As long as you control three or more artifacts, this creature gets +2/+2 and can attack as though it didn't have defender.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SPIRE_SERPENT, "Spire Serpent", "{4}{U}", &["Serpent"], 3, 5)
        .with_keywords(&[Keyword::Defender])
        .with_ability(self_static(
            metalcraft(),
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached_self(),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(2),
            },
        ))
        // Rule 702.3b.
        .with_ability(self_static(
            metalcraft(),
            StaticAbility::AttackAsThoughNoDefender {
                filter: ObjectFilter::attached_self(),
            },
        ))
}
