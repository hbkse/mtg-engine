use crate::helpers::*;
use crate::ids::SKYCAT_SOVEREIGN;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Skycat Sovereign: Flying
// This creature gets +1/+1 for each other creature you control with flying.
// {2}{W}{U}: Create a 1/1 white Cat Bird creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKYCAT_SOVEREIGN,
        "Skycat Sovereign",
        "{W}{U}",
        &["Elemental", "Cat"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: count(
            creatures_you_control()
                .with_keyword(Keyword::Flying)
                .other(),
        ),
        toughness: count(
            creatures_you_control()
                .with_keyword(Keyword::Flying)
                .other(),
        ),
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{2}{W}{U}")],
            vec![],
            Effect::create_tokens(token("iko", token_ids::CAT_BIRD), 1),
        )
        .with_text("{2}{W}{U}: Create a 1/1 white Cat Bird creature token with flying."),
    )
}
