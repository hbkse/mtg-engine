use crate::helpers::*;
use crate::ids::YOUNG_RED_DRAGON_BATHE_IN_GOLD;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Young Red Dragon: Flying
// This creature can't block.
// // Bathe in Gold: Create a Treasure token. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YOUNG_RED_DRAGON_BATHE_IN_GOLD,
        "Young Red Dragon",
        "{3}{R}",
        &["Dragon"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
    .with_adventure(
        CardDefinition::instant(YOUNG_RED_DRAGON_BATHE_IN_GOLD, "Bathe in Gold", "{1}{R}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![],
                Effect::create_tokens(token("clb", token_ids::TREASURE), 1),
            ),
    )
}
