use crate::helpers::*;
use crate::ids::SIGARDA_HERONS_GRACE;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sigarda, Heron's Grace: Flying
// You and Humans you control have hexproof.
// {2}, Exile a card from your graveyard: Create a 1/1 white Human Soldier creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIGARDA_HERONS_GRACE,
        "Sigarda, Heron's Grace",
        "{3}{G}{W}",
        &["Angel"],
        4,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::YouHave(Box::new(
        Ability::Keyword(Keyword::Hexproof),
    ))))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::permanent().subtype("Human").you_control(),
        ability: Box::new(Ability::Keyword(Keyword::Hexproof)),
    }))
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}"),
                Cost::ExileMatching(ObjectFilter::card_in_graveyard().you_control()),
            ],
            vec![],
            Effect::create_tokens(token("soi", token_ids::HUMAN_SOLDIER_1_1_WHITE), 1),
        )
        .with_text("{2}, Exile a card from your graveyard: Create a 1/1 white Human Soldier creature token."),
    )
}
