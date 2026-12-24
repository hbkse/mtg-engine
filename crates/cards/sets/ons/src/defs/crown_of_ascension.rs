use crate::helpers::*;
use crate::ids::CROWN_OF_ASCENSION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Crown of Ascension: Enchant creature
// Enchanted creature has flying.
// Sacrifice this Aura: Enchanted creature and other creatures that share a creature type with it gain flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CROWN_OF_ASCENSION,
        "Crown of Ascension",
        "{1}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
    .with_ability(crown(
        |them| Effect::gain_keyword(them, Keyword::Flying),
        "Sacrifice this Aura: Enchanted creature and other creatures that share a creature type with it gain flying until end of turn.",
    ))
}
