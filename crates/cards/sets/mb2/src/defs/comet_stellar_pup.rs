use crate::helpers::*;
use crate::ids::COMET_STELLAR_PUP;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Comet, Stellar Pup: 0: Roll a six-sided die.
// 1 or 2 — [+2], then create two 1/1 green Squirrel creature tokens. They gain haste until end of turn.
// 3 — [−1], then return a card with mana value 2 or less from your graveyard to your hand.
// 4 or 5 — Comet deals damage equal to the number of loyalty counters on him to a creature or player, then [−2].
// 6 — [+1], and you may activate Comet's loyalty ability two more times this turn.
pub fn card() -> CardDefinition {
    // In a result, "[+N]" and "[−N]" are instructions: put or remove that
    // many loyalty counters.
    let plus = |n| Effect::PutCounters {
        on: Objects::This,
        counter: CounterKind::Loyalty,
        count: Amount::Fixed(n),
    };
    let minus = |n| Effect::RemoveCounters {
        from: Objects::This,
        counter: CounterKind::Loyalty,
        count: Amount::Fixed(n),
    };
    let damage = |to| Effect::DealDamage {
        from: Objects::This,
        to,
        amount: Amount::Quantity {
            of: Objects::This,
            what: Quantity::Counters(CounterKind::Loyalty),
        },
    };
    // Rule 606.3's exception.
    let once_more = || {
        Ability::Static(StaticAbility::AdditionalLoyaltyActivation {
            filter: ObjectFilter::them(),
        })
    };
    CardDefinition::planeswalker(
        COMET_STELLAR_PUP,
        "Comet, Stellar Pup",
        "{2}{R}{W}",
        "Comet",
        5,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            0,
            vec![],
            Effect::roll_die(
                6,
                vec![
                    (
                        1,
                        2,
                        Effect::seq(vec![
                            plus(2),
                            Effect::create_tokens(token("pcy", token_ids::SQUIRREL), 2)
                                .named("created"),
                            Effect::gain_keyword(Objects::named("created"), Keyword::Haste),
                        ]),
                    ),
                    (
                        3,
                        3,
                        Effect::seq(vec![
                            minus(1),
                            Effect::choose_objects(
                                PlayerRef::Controller,
                                ObjectFilter::card_in_graveyard()
                                    .you_control()
                                    .max_mana_value(2),
                                1,
                            )
                            .named("chosen"),
                            Effect::ReturnToHand(Objects::named("chosen")),
                        ]),
                    ),
                    (
                        4,
                        5,
                        Effect::seq(vec![
                            // Rule 608.2d: chosen as it resolves, not a
                            // target.
                            Effect::ChoiceOf(vec![
                                damage(DamageTo::Players(PlayerRef::EachOpponent))
                                    .worded("Your opponent"),
                                Effect::seq(vec![
                                    Effect::choose_objects(
                                        PlayerRef::Controller,
                                        ObjectFilter::creature(),
                                        1,
                                    )
                                    .named("creature"),
                                    damage(DamageTo::Each(
                                        ObjectFilter::creature().among(Objects::named("creature")),
                                    )),
                                ])
                                .worded("A creature"),
                                damage(DamageTo::Players(PlayerRef::Controller)).worded("You"),
                            ]),
                            minus(2),
                        ]),
                    ),
                    (
                        6,
                        6,
                        Effect::seq(vec![
                            plus(1),
                            Effect::GrantPlayerAbilities {
                                player: PlayerRef::Controller,
                                abilities: vec![once_more(), once_more()],
                                about: Some(Objects::This),
                            },
                        ]),
                    ),
                ],
            ),
        )
        .with_text("0: Roll a six-sided die."),
    )
}
