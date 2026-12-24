use crate::ids::COVENANT_OF_BLOOD;
use mtg_engine_core::ability::Keyword::Convoke;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Covenant of Blood: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Covenant of Blood deals 4 damage to any target and you gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(COVENANT_OF_BLOOD, "Covenant of Blood", "{6}{B}")
        .with_keywords(&[Convoke])
        .spell(
            vec![TargetSpec::any_target()],
            Effect::seq(vec![Effect::damage(4, 0), Effect::gain_life(4)]),
        )
}
