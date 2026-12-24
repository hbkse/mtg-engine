use crate::ids::KRANG_SHREDDER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, ExileUntil, Objects, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Krang & Shredder: Whenever Krang & Shredder enter or attack, each opponent exiles cards from the top of their library until they exile a nonland card.
// Disappear — At the beginning of your end step, if a permanent left the battlefield under your control this turn, you may cast a card exiled with Krang & Shredder without paying its mana cost.
pub fn card() -> CardDefinition {
    let disappear = Condition::happened_this_turn(EventFilter::leaves_battlefield(
        ObjectFilter::permanent().you_control(),
    ));
    CardDefinition::creature(
        KRANG_SHREDDER,
        "Krang & Shredder",
        "{4}{U/B}{U/B}",
        &["Utrom", "Human", "Ninja"],
        6,
        7,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::ExileFromTopUntil {
                player: PlayerRef::EachOpponent,
                until: ExileUntil::Matching(ObjectFilter::card_in_exile().not_type(CardType::Land)),
                with_source: true,
            },
        )
        .with_text("Whenever Krang & Shredder enter or attack, each opponent exiles cards from the top of their library until they exile a nonland card."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            disappear,
            vec![],
            Effect::seq(vec![
                Effect::choose_objects(
                    PlayerRef::Controller,
                    ObjectFilter::card_in_exile()
                        .not_type(CardType::Land)
                        .exiled_with_source(),
                    1,
                ).named("chosen"),
                Effect::CastIfAble {
less: 0,
                    any_mana: false,
                    transformed: false,
                    face_down: false,
                    spell_max_mana_value: None,
                    spells: None,
                    what: Objects::named("chosen"),
                    player: PlayerRef::Controller,
                    free: true,
                    optional: true,
                    exiled_instead_of_graveyard: false,
                    cost: None,
                },
            ]),
        )
        .with_text("Disappear — At the beginning of your end step, if a permanent left the battlefield under your control this turn, you may cast a card exiled with Krang & Shredder without paying its mana cost."),
    )
}
