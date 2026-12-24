use crate::helpers::*;
use crate::ids::MINES_OF_MORIA;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Mines of Moria: Mines of Moria enters tapped unless you control a legendary creature.
// {T}: Add {R}.
// {3}{R}, {T}, Exile three cards from your graveyard: Create two Treasure tokens.
pub fn card() -> CardDefinition {
    CardDefinition::land(MINES_OF_MORIA, "Mines of Moria")
        .legendary()
        .with_ability(enters_tapped_unless(you_control_one(
            ObjectFilter::creature()
                .supertype(Supertype::Legendary)
                .you_control(),
        )))
        .with_ability(Ability::tap_for_mana(ManaType::Red))
        .with_ability(
            Ability::activated(
                vec![
                    mana("{3}{R}"),
                    Cost::Tap,
                    Cost::exile_cards(ObjectFilter::card_in_graveyard().you_own(), 3),
                ],
                vec![],
                Effect::create_tokens(token("ltr", token_ids::TREASURE), 2),
            )
            .with_text(
                "{3}{R}, {T}, Exile three cards from your graveyard: Create two Treasure tokens.",
            ),
        )
}
