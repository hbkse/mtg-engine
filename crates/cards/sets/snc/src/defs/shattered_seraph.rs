use crate::helpers::*;
use crate::ids::SHATTERED_SERAPH;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType::*;

// Shattered Seraph: Flying
// When this creature enters, you gain 3 life.
// {2}, Exile this card from your hand: Target land gains "{T}: Add {W}, {U}, or {B}" until this card is cast from exile. You may cast this card for as long as it remains exiled.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHATTERED_SERAPH,
        "Shattered Seraph",
        "{4}{W}{U}{B}",
        &["Angel", "Rogue"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::gain_life(3))
            .with_text("When this creature enters, you gain 3 life."),
    )
    .with_ability(exile_from_hand_land_mana([White, Blue, Black]))
}
