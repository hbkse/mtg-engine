use crate::helpers::*;
use crate::ids::PLAN_THE_HEIST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Plan the Heist: Surveil 3 if you have no cards in hand. Then draw three cards. (To surveil 3, look at the top three cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)
// Plot {3}{U} (You may pay {3}{U} and exile this card from your hand. Cast it as a sorcery on a later turn without paying its mana cost. Plot only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PLAN_THE_HEIST, "Plan the Heist", "{2}{U}{U}")
        .with_ability(Ability::plot("{3}{U}"))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::when(
                    Condition::AmountEquals {
                        amount: count(ObjectFilter::card_in_hand().you_control()),
                        n: 0,
                    },
                    Effect::surveil(3),
                ),
                Effect::draw(3),
            ]),
        )
}
