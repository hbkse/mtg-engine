use crate::helpers::*;
use crate::ids::HAVENGUL_RUNEBINDER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;

// Havengul Runebinder: {2}{U}, {T}, Exile a creature card from your graveyard: Create a 2/2 black Zombie creature token, then put a +1/+1 counter on each Zombie creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HAVENGUL_RUNEBINDER, "Havengul Runebinder", "{2}{U}{U}", &["Human", "Wizard"], 2, 2)
        .with_ability(
            Ability::activated(
                vec![mana("{2}{U}"), Cost::Tap, Cost::ExileMatching(creature_card_in_your_graveyard())],
                vec![],
                Effect::seq(vec![
                    Effect::create_tokens(token("dka", token_ids::ZOMBIE_2_2_BLACK), 1),
                    Effect::PutCounters {
                        on: Objects::Matching(creatures_you_control().subtype("Zombie")),
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::Fixed(1),
                    },
                ]),
            )
            .with_text("{2}{U}, {T}, Exile a creature card from your graveyard: Create a 2/2 black Zombie creature token, then put a +1/+1 counter on each Zombie creature you control."),
        )
}
