use crate::helpers::*;
use crate::ids::WURMCOIL_ENGINE;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Wurmcoil Engine: Deathtouch, lifelink
// When this creature dies, create a 3/3 colorless Phyrexian Wurm artifact creature token with deathtouch and a 3/3 colorless Phyrexian Wurm artifact creature token with lifelink.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WURMCOIL_ENGINE,
        "Wurmcoil Engine",
        "{6}",
        &["Phyrexian", "Wurm"],
        6,
        6,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Deathtouch, Keyword::Lifelink])
    .with_ability(
        Ability::when_dies(Effect::create_together(vec![
            Effect::create_tokens(
                token("som", token_ids::WURM_3_3_COLORLESS_ARTIFACT_DEATHTOUCH),
                1,
            ),
            Effect::create_tokens(
                token("som", token_ids::WURM_3_3_COLORLESS_ARTIFACT_LIFELINK),
                1,
            ),
        ]))
        .with_text("When this creature dies, create a 3/3 colorless Phyrexian Wurm artifact creature token with deathtouch and a 3/3 colorless Phyrexian Wurm artifact creature token with lifelink."),
    )
}
