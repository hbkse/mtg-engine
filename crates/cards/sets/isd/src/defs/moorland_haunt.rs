use crate::helpers::*;
use crate::ids::MOORLAND_HAUNT;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;

// Moorland Haunt: {T}: Add {C}.
// {W}{U}, {T}, Exile a creature card from your graveyard: Create a 1/1 white Spirit creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::land(MOORLAND_HAUNT, "Moorland Haunt")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![
                    mana("{W}{U}"),
                    Cost::Tap,
                    Cost::ExileMatching(creature_card_in_your_graveyard()),
                ],
                vec![],
                Effect::create_tokens(token("isd", token_ids::SPIRIT_1_1_WHITE_FLYING), 1),
            )
            .with_text("{W}{U}, {T}, Exile a creature card from your graveyard: Create a 1/1 white Spirit creature token with flying."),
        )
}
