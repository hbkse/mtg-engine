use crate::helpers::*;
use crate::ids::PLANETARIUM_OF_WAN_SHI_TONG;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};

// Planetarium of Wan Shi Tong: {1}, {T}: Scry 2.
// Whenever you scry or surveil, look at the top card of your library. You may cast that card without paying its mana cost. Do this only once each turn. (Look at the card after you scry or surveil.)
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::artifact(
        PLANETARIUM_OF_WAN_SHI_TONG,
        "Planetarium of Wan Shi Tong",
        "{6}",
    )
    .legendary()
    .with_ability(
        Ability::activated(vec![mana("{1}"), Cost::Tap], vec![], Effect::scry(2))
            .with_text("{1}, {T}: Scry 2."),
    )
    .with_ability(
        // Rule 603.2h: once a card has been cast this way this turn, it
        // doesn't trigger again.
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::scries(Who::You), Trigger::surveils(Who::You)]),
            vec![],
            Effect::seq(vec![
                Effect::LookAt {
                    what: top(),
                    player: PlayerRef::Controller,
                },
                Effect::CastIfAble {
less: 0,
                    any_mana: false,
                    transformed: false,
                    face_down: false,
                    spell_max_mana_value: None,
                    spells: None,
                    what: top(),
                    player: PlayerRef::Controller,
                    free: true,
                    optional: true,
                    exiled_instead_of_graveyard: false,
                    cost: None,
                }.named("cast"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("cast"),
                        n: 1,
                    },
                    Effect::DoneOnceThisTurn,
                ),
            ]),
        )
        .do_only_once_each_turn()
        .with_text("Whenever you scry or surveil, look at the top card of your library. You may cast that card without paying its mana cost. Do this only once each turn."),
    )
}
