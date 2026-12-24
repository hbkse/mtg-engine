use crate::helpers::*;
use crate::ids::LYRA_TOLARIAN_ARCHANGEL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::turn::Step;

// Lyra, Tolarian Archangel: Flying At the beginning of each end step, if you've drawn three or more cards this turn, create a 3/3 blue Angel creature token with flying. {3}{U}{U}: Until end of turn, whenever Lyra deals combat damage to a player, draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LYRA_TOLARIAN_ARCHANGEL,
        "Lyra, Tolarian Archangel",
        "{1}{U}{U}",
        &["Angel", "Wizard"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::Any),
            Condition::AmountAtLeast {
                amount: Amount::cards_drawn_this_turn(),
                n: 3,
            },
            vec![],
            Effect::create_tokens(
                token("fra", token_ids::ANGEL_3_3_BLUE),
                1,
            ),
        )
        .with_text("At the beginning of each end step, if you've drawn three or more cards this turn, create a 3/3 blue Angel creature token with flying."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{U}{U}")],
            vec![],
            Effect::gain_ability(
                Objects::This,
                Ability::triggered(
                    Trigger::this_deals_combat_damage_to_player(),
                    vec![],
                    Effect::draw(2),
                )
                .with_text("Whenever Lyra deals combat damage to a player, draw two cards."),
            ),
        )
        .with_text("{3}{U}{U}: Until end of turn, whenever Lyra deals combat damage to a player, draw two cards."),
    )
}
