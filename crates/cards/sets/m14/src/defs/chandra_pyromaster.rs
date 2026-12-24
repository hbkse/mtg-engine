use crate::helpers::*;
use crate::ids::CHANDRA_PYROMASTER;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayUntil, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Chandra, Pyromaster: +1: Chandra deals 1 damage to target player or planeswalker and 1 damage to up to one target creature that player or that planeswalker's controller controls. That creature can't block this turn.
// 0: Exile the top card of your library. You may play it this turn.
// −7: Exile the top ten cards of your library. Choose an instant or sorcery card exiled this way and copy it three times. You may cast the copies without paying their mana costs.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        CHANDRA_PYROMASTER,
        "Chandra, Pyromaster",
        "{2}{R}{R}",
        "Chandra",
        4,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![
                TargetSpec::player_or_planeswalker(),
                TargetSpec::object(
                    ObjectFilter::creature().controlled_by_target_or_its_controller(0),
                )
                .optional()
                .separate_word(),
            ],
            Effect::seq(vec![
                Effect::damage_at_once(
                    Objects::This,
                    vec![
                        (DamageTo::Target(0), Amount::Fixed(1)),
                        (DamageTo::Target(1), Amount::Fixed(1)),
                    ],
                ),
                Effect::restrict(Objects::Target(1), Restriction::CantBlock),
            ]),
        )
        .with_text("+1: Chandra deals 1 damage to target player or planeswalker and 1 damage to up to one target creature that player or that planeswalker's controller controls. That creature can't block this turn."),
    )
    .with_ability(
        Ability::loyalty(0, vec![], may_play_top(1, None, PlayUntil::EndOfTurn)).with_text("0: Exile the top card of your library. You may play it this turn."),
    )
    .with_ability(
        Ability::loyalty(
            -7,
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(10)),
                })
                .named("exiled"),
                Effect::choose_objects(
                    PlayerRef::Controller,
                    ObjectFilter::card_in_exile()
                        .any_type(&[CardType::Instant, CardType::Sorcery])
                        .among(Objects::named("exiled")),
                    1,
                )
                .named("chosen"),
                // Rule 707.12a: three copies, each cast (or not) in turn.
                Effect::Repeat {
                    times: Amount::Fixed(3),
                    effect: Box::new(Effect::cast_copy_of(Objects::named("chosen"), true)),
                },
            ]),
        )
        .with_text("−7: Exile the top ten cards of your library. Choose an instant or sorcery card exiled this way and copy it three times. You may cast the copies without paying their mana costs."),
    )
}
