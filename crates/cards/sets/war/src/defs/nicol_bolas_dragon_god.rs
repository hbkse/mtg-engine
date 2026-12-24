use crate::ids::NICOL_BOLAS_DRAGON_GOD;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Nicol Bolas, Dragon-God: Nicol Bolas has all loyalty abilities of all other planeswalkers on the battlefield.
// +1: You draw a card. Each opponent exiles a card from their hand or a permanent they control.
// −3: Destroy target creature or planeswalker.
// −8: Each opponent who doesn't control a legendary creature or planeswalker loses the game.
pub fn card() -> CardDefinition {
    let planeswalker = || ObjectFilter::permanent().with_type(CardType::Planeswalker);
    CardDefinition::planeswalker(
        NICOL_BOLAS_DRAGON_GOD,
        "Nicol Bolas, Dragon-God",
        "{U}{B}{B}{B}{R}",
        "Bolas",
        4,
    )
    .legendary()
    // Rules 613.1f / 606.2.
    .with_ability(Ability::Static(StaticAbility::has_loyalty_abilities_of(
        planeswalker().other(),
    )))
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::seq(vec![
                Effect::draw(1),
                Effect::ForEachPlayer {
                    players: PlayerRef::EachOpponent,
                    effect: Box::new(Effect::seq(vec![
                        Effect::choose_objects(
                            PlayerRef::ThatPlayer,
                            ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                                ObjectFilter::card_in_hand().controlled_by_that_player(),
                                ObjectFilter::permanent().controlled_by_that_player(),
                            ]),
                            1,
                        ).named("chosen"),
                        Effect::exile(Objects::named("chosen")),
                    ])),
                },
            ]),
        )
        .with_text("+1: You draw a card. Each opponent exiles a card from their hand or a permanent they control."),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![TargetSpec::object(
                ObjectFilter::permanent().any_type(&[CardType::Creature, CardType::Planeswalker]),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("−3: Destroy target creature or planeswalker."),
    )
    .with_ability(
        Ability::loyalty(
            -8,
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::when(
                    Condition::Not(Box::new(Condition::AmountAtLeast {
                        amount: Amount::Aggregate {
                            over: Objects::Matching(
                                ObjectFilter::permanent()
                                    .any_type(&[CardType::Creature, CardType::Planeswalker])
                                    .supertype(Supertype::Legendary)
                                    .controlled_by_that_player(),
                            ),
                            what: Aggregate::Count,
                        },
                        n: 1,
                    })),
                    Effect::LoseGame {
                        player: PlayerRef::ThatPlayer,
                    },
                )),
            },
        )
        .with_text("−8: Each opponent who doesn't control a legendary creature or planeswalker loses the game."),
    )
}
