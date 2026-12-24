use crate::helpers::*;
use crate::ids::CLACHAN_FESTIVAL;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Clachan Festival: When this enchantment enters, create two 1/1 green and white Kithkin creature tokens.
// {4}{W}: Create a 1/1 green and white Kithkin creature token.
pub fn card() -> CardDefinition {
    let kithkin = |n| Effect::create_tokens(token("ecl", token_ids::KITHKIN), n);
    CardDefinition::enchantment(CLACHAN_FESTIVAL, "Clachan Festival", "{2}{W}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Kithkin"])
        .with_ability(Ability::when_enters(kithkin(2)).with_text(
            "When this enchantment enters, create two 1/1 green and white Kithkin creature tokens.",
        ))
        .with_ability(
            Ability::activated(vec![mana("{4}{W}")], vec![], kithkin(1))
                .with_text("{4}{W}: Create a 1/1 green and white Kithkin creature token."),
        )
}
