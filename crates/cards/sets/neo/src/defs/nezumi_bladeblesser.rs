use crate::helpers::*;
use crate::ids::NEZUMI_BLADEBLESSER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Nezumi Bladeblesser: This creature has deathtouch as long as you control an artifact.
// This creature has menace as long as you control an enchantment. (It can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    let has = |card_type: CardType, keyword: Keyword| {
        Ability::as_long_as(
            control_at_least(ObjectFilter::permanent().with_type(card_type), 1),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(keyword)),
            },
        )
    };
    CardDefinition::creature(
        NEZUMI_BLADEBLESSER,
        "Nezumi Bladeblesser",
        "{2}{B}",
        &["Rat", "Samurai"],
        3,
        2,
    )
    .with_ability(has(CardType::Artifact, Keyword::Deathtouch))
    .with_ability(has(CardType::Enchantment, Keyword::Menace))
}
