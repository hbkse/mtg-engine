use crate::helpers::*;
use crate::ids::GALAZETH_PRISMARI;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Galazeth Prismari: Flying
// When Galazeth Prismari enters, create a Treasure token.
// Artifacts you control have "{T}: Add one mana of any color. Spend this mana only to cast an instant or sorcery spell."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GALAZETH_PRISMARI,
        "Galazeth Prismari",
        "{2}{U}{R}",
        &["Elder", "Dragon"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("stx", token_ids::TREASURE), 1))
            .with_text("When Galazeth Prismari enters, create a Treasure token."),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::permanent()
            .with_type(CardType::Artifact)
            .you_control(),
        ability: Box::new(instant_or_sorcery_mana(
            vec![Cost::Tap],
            ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            },
        )),
    }))
}
