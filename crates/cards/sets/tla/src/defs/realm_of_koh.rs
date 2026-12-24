use crate::helpers::*;
use crate::ids::REALM_OF_KOH;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::Land, Supertype::Basic};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType::Black;
use mtg_engine_core::target::ObjectFilter;

// Realm of Koh: This land enters tapped unless you control a basic land.
// {T}: Add {B}.
// {3}{B}, {T}: Create a 1/1 colorless Spirit creature token with "This token can't block or be blocked by non-Spirit creatures."
pub fn card() -> CardDefinition {
    CardDefinition::land(REALM_OF_KOH, "Realm of Koh")
        .with_ability(enters_tapped_unless(you_control_one(
            ObjectFilter::permanent()
                .with_type(Land)
                .supertype(Basic)
                .you_control(),
        )))
        .with_ability(Ability::tap_for_mana(Black))
        .with_ability(
            Ability::activated(
                vec![mana("{3}{B}"), Cost::Tap],
                vec![],
                Effect::create_tokens(token("tla", token_ids::SPIRIT_1_1_COLORLESS_THIS_TOKEN_CANT_BLOCK), 1),
            )
            .with_text("{3}{B}, {T}: Create a 1/1 colorless Spirit creature token with \"This token can't block or be blocked by non-Spirit creatures.\""),
        )
}
