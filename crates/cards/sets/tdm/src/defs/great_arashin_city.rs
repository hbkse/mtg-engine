use crate::helpers::*;
use crate::ids::GREAT_ARASHIN_CITY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType::Black;
use mtg_engine_core::target::ObjectFilter;

// Great Arashin City: This land enters tapped unless you control a Forest or a Plains.
// {T}: Add {B}.
// {1}{B}, {T}, Exile a creature card from your graveyard: Create a 1/1 white Spirit creature token.
pub fn card() -> CardDefinition {
    CardDefinition::land(GREAT_ARASHIN_CITY, "Great Arashin City")
        .with_ability(enters_tapped_unless(you_control_one(
            ObjectFilter::permanent()
                .subtype("Forest")
                .subtype("Plains"),
        )))
        .with_ability(Ability::tap_for_mana(Black))
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}{B}"),
                    Cost::Tap,
                    Cost::ExileMatching(creature_card_in_your_graveyard()),
                ],
                vec![],
                Effect::create_tokens(token("tdm", token_ids::SPIRIT_1_1_WHITE), 1),
            )
            .with_text("{1}{B}, {T}, Exile a creature card from your graveyard: Create a 1/1 white Spirit creature token."),
        )
}
