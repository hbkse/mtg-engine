use crate::ids::STOKE_THE_FLAMES;
use mtg_engine_core::ability::Keyword::Convoke;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Stoke the Flames: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Stoke the Flames deals 4 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(STOKE_THE_FLAMES, "Stoke the Flames", "{2}{R}{R}")
        .with_keywords(&[Convoke])
        .spell(vec![TargetSpec::any_target()], Effect::damage(4, 0))
}
