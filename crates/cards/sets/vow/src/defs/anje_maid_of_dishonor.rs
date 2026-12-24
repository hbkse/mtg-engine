use crate::helpers::*;
use crate::ids::ANJE_MAID_OF_DISHONOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Anje, Maid of Dishonor: Whenever Anje and/or one or more other Vampires you control enter, create a Blood token. This ability triggers only once each turn.
// {2}, Sacrifice another creature or a Blood token: Each opponent loses 2 life and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANJE_MAID_OF_DISHONOR,
        "Anje, Maid of Dishonor",
        "{2}{B}{R}",
        &["Vampire"],
        4,
        5,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(EventFilter::enters(
                ObjectFilter::permanent().subtype("Vampire").you_control(),
            )),
            vec![],
            Effect::create_tokens(token("vow", token_ids::BLOOD), 1),
        )
        .triggers_only_once_each_turn()
        .with_text("Whenever Anje and/or one or more other Vampires you control enter, create a Blood token. This ability triggers only once each turn."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}"),
                Cost::SacrificeMatching(
                    ObjectFilter::permanent().you_control().any_of(vec![
                        ObjectFilter::creature().other(),
                        ObjectFilter::permanent().token(true).subtype("Blood"),
                    ]),
                ),
            ],
            vec![],
            drain(2),
        )
        .with_text("{2}, Sacrifice another creature or a Blood token: Each opponent loses 2 life and you gain 2 life."),
    )
}
