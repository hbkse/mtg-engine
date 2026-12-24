use crate::helpers::*;
use crate::ids::WURMCOIL_LARVA;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Wurmcoil Larva: Deathtouch, lifelink
// When this creature dies, create a 1/2 black Phyrexian Wurm artifact creature token with deathtouch and a 2/1 black Phyrexian Wurm artifact creature token with lifelink.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WURMCOIL_LARVA, "Wurmcoil Larva", "{3}{B}{B}", &["Phyrexian", "Wurm"], 3, 3)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Deathtouch, Keyword::Lifelink])
        .with_ability(
            Ability::when_dies(Effect::create_together(vec![
                Effect::create_tokens(token("mh3", token_ids::PHYREXIAN_WURM_1_2_BLACK), 1),
                Effect::create_tokens(token("mh3", token_ids::PHYREXIAN_WURM_2_1_BLACK), 1),
            ]))
            .with_text("When this creature dies, create a 1/2 black Phyrexian Wurm artifact creature token with deathtouch and a 2/1 black Phyrexian Wurm artifact creature token with lifelink."),
        )
}
