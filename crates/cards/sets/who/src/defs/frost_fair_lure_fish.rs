use crate::helpers::*;
use crate::ids::FROST_FAIR_LURE_FISH;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Frost Fair Lure Fish: When this creature enters, create two 1/1 blue Fish creature tokens and create two tapped Treasure tokens.
// Fish you control have haste and can't be blocked by Humans.
// Foretell {3}{U}{R}
pub fn card() -> CardDefinition {
    let fish = || ObjectFilter::permanent().subtype("Fish").you_control();
    CardDefinition::creature(
        FROST_FAIR_LURE_FISH,
        "Frost Fair Lure Fish",
        "{5}{U}{R}",
        &["Fish"],
        7,
        7,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::create_tokens(token("who", token_ids::FISH_1_1_BLUE), 2),
            Effect::create_tokens(token("who", token_ids::TREASURE), 2).tokens_tapped(),
        ]))
        .with_text("When this creature enters, create two 1/1 blue Fish creature tokens and create two tapped Treasure tokens."),
    )
    .with_ability(Ability::grant(fish(), Keyword::Haste))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: fish(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::permanent().subtype("Human")),
    }))
    .with_ability(Ability::foretell("{3}{U}{R}"))
}
