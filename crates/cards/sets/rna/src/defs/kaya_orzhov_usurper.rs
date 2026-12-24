use crate::helpers::*;
use crate::ids::KAYA_ORZHOV_USURPER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter, TargetSpec};

// Kaya, Orzhov Usurper: +1: Exile up to two target cards from a single graveyard. You gain 2 life if at least one creature card was exiled this way.
// −1: Exile target nonland permanent with mana value 1 or less.
// −5: Kaya deals damage to target player equal to the number of cards that player owns in exile and you gain that much life.
pub fn card() -> CardDefinition {
    let creature_card = |i: usize| Condition::Matches {
        what: Objects::Target(i),
        filter: ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature),
    };
    let their_exile =
        || count(ObjectFilter::card_in_exile().owned_by(ControllerFilter::TargetPlayer(0)));
    CardDefinition::planeswalker(
        KAYA_ORZHOV_USURPER,
        "Kaya, Orzhov Usurper",
        "{1}{W}{B}",
        "Kaya",
        3,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![
                TargetSpec::object(ObjectFilter::card_in_graveyard()).optional(),
                TargetSpec::object(ObjectFilter::card_in_graveyard())
                    .optional()
                    .same_zone_as(0),
            ],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                Effect::exile(Objects::Target(1)),
                Effect::when(
                    Condition::Any(vec![creature_card(0), creature_card(1)]),
                    Effect::gain_life(2),
                ),
            ]),
        )
        .with_text("+1: Exile up to two target cards from a single graveyard. You gain 2 life if at least one creature card was exiled this way."),
    )
    .with_ability(
        Ability::loyalty(
            -1,
            vec![TargetSpec::object(nonland_permanent().max_mana_value(1))],
            Effect::exile(Objects::Target(0)),
        )
        .with_text("−1: Exile target nonland permanent with mana value 1 or less."),
    )
    .with_ability(
        Ability::loyalty(
            -5,
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Target(0)),
                    amount: their_exile(),
                },
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: their_exile(),
                },
            ]),
        )
        .with_text("−5: Kaya deals damage to target player equal to the number of cards that player owns in exile and you gain that much life."),
    )
}
