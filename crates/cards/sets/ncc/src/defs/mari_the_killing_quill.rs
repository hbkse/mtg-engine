use crate::helpers::*;
use crate::ids::MARI_THE_KILLING_QUILL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Mari, the Killing Quill: Whenever a creature an opponent controls dies, exile it with a hit counter on it.
// Assassins, Mercenaries, and Rogues you control have deathtouch and "Whenever this creature deals combat damage to a player, you may remove a hit counter from a card that player owns in exile. If you do, draw a card and create two Treasure tokens."
pub fn card() -> CardDefinition {
    let hit = || named("hit");
    let assassins_and_so_on = || {
        ObjectFilter::permanent()
            .subtype("Assassin")
            .subtype("Mercenary")
            .subtype("Rogue")
            .you_control()
    };
    CardDefinition::creature(
        MARI_THE_KILLING_QUILL,
        "Mari, the Killing Quill",
        "{1}{B}{B}",
        &["Vampire", "Assassin"],
        3,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::dies(opponents_creatures()),
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::Triggering).named("exiled"),
                put_counters(Objects::named("exiled"), hit(), 1),
            ]),
        )
        .with_text("Whenever a creature an opponent controls dies, exile it with a hit counter on it."),
    )
    .with_ability(Ability::grant(assassins_and_so_on(), Keyword::Deathtouch))
    .with_ability(have(
        assassins_and_so_on(),
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_exile()
                        .owned_by(ControllerFilter::TriggeringPlayer)
                        .with_counter(hit()),
                    count: Amount::Fixed(1),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }
                .named("chosen"),
                Effect::RemoveCounters {
                    from: Objects::named("chosen"),
                    counter: hit(),
                    count: Amount::Fixed(1),
                }
                .named("removed"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("removed"),
                        n: 1,
                    },
                    Effect::seq(vec![
                        Effect::draw(1),
                        Effect::create_tokens(token("ncc", token_ids::TREASURE), 2),
                    ]),
                ),
            ]),
        )
        .with_text("Whenever this creature deals combat damage to a player, you may remove a hit counter from a card that player owns in exile. If you do, draw a card and create two Treasure tokens."),
    ))
}
