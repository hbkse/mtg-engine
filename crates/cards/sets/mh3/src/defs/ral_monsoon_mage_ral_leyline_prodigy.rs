use crate::helpers::*;
use crate::ids::RAL_MONSOON_MAGE_RAL_LEYLINE_PRODIGY;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, Condition, DamageTo, Effect, Objects, PlayTerms, PlayUntil, PlayerRef,
};
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ral, Monsoon Mage: Instant and sorcery spells you cast cost {1} less to cast.
// Whenever you cast an instant or sorcery spell during your turn, flip a coin. If you lose the flip, Ral deals 1 damage to you. If you win the flip, you may exile Ral. If you do, return him to the battlefield transformed under his owner's control.
// // Ral, Leyline Prodigy: Ral enters with an additional loyalty counter on him for each instant and sorcery spell you've cast this turn.
// +1: Until your next turn, instant and sorcery spells you cast cost {1} less to cast.
// −2: Ral deals 2 damage divided as you choose among one or two targets. Draw a card if you control a blue permanent other than Ral.
// −8: Exile the top eight cards of your library. You may cast instant and sorcery spells from among them this turn without paying their mana costs.
pub fn card() -> CardDefinition {
    let cost_less = || StaticAbility::CostReduction {
        spells: instant_or_sorcery_spell(),
        amount: 1,
        per: None,
    };
    CardDefinition::creature(
        RAL_MONSOON_MAGE_RAL_LEYLINE_PRODIGY,
        "Ral, Monsoon Mage",
        "{1}{R}",
        &["Human", "Wizard"],
        1,
        3,
    )
    .legendary()
    .with_ability(Ability::Static(cost_less()))
    .with_ability(
        Ability::triggered(
            Trigger::While {
                trigger: Box::new(you_cast_instant_or_sorcery()),
                condition: Condition::YourTurn,
            },
            vec![],
            Effect::flip_coin(
                // Rule 712.11a; "Ral" is the permanent, not a card he became
                // after leaving (400.7).
                Some(Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::exile(Objects::Matching(ObjectFilter::attached_self()))
                            .named("exiled"),
                        Effect::put_onto_battlefield_transformed(
                            Objects::named("exiled"),
                            PlayerRef::OwnerOfThis,
                            None,
                        ),
                    ])),
                }),
                Some(Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Controller),
                    amount: Amount::Fixed(1),
                }),
            ),
        )
        .with_text("Whenever you cast an instant or sorcery spell during your turn, flip a coin. If you lose the flip, Ral deals 1 damage to you. If you win the flip, you may exile Ral. If you do, return him to the battlefield transformed under his owner's control."),
    )
    .with_back_face(
        CardDefinition::planeswalker(
            RAL_MONSOON_MAGE_RAL_LEYLINE_PRODIGY,
            "Ral, Leyline Prodigy",
            "",
            "Ral",
            2,
        )
        .legendary()
        // Rule 204: his color indicator.
        .with_color_indicator(&[Color::Blue, Color::Red])
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::Loyalty,
            count: Amount::spells_cast_this_turn(instant_or_sorcery_spell()),
            condition: None,
        }))
        .with_ability(
            Ability::loyalty(
                1,
                vec![],
                // Rules 601.2f / 611.2a.
                Effect::UntilYourNextTurn(Box::new(Effect::player_gets(
                    PlayerRef::Controller,
                    cost_less(),
                ))),
            )
            .with_text("+1: Until your next turn, instant and sorcery spells you cast cost {1} less to cast."),
        )
        .with_ability(
            Ability::loyalty(
                -2,
                vec![TargetSpec::any_target().divided_among_at_most(2, 2)],
                Effect::seq(vec![
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::EachTarget,
                        amount: Amount::Listings,
                    },
                    Effect::when(
                        you_control_one(ObjectFilter::permanent().color(Color::Blue).other()),
                        Effect::draw(1),
                    ),
                ]),
            )
            .with_text("−2: Ral deals 2 damage divided as you choose among one or two targets. Draw a card if you control a blue permanent other than Ral."),
        )
        .with_ability(
            Ability::loyalty(
                -8,
                vec![],
                Effect::seq(vec![
                    Effect::exile(Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(Amount::Fixed(8)),
                    })
                    .named("exiled"),
                    Effect::MayPlay {
                        what: Objects::named("exiled"),
                        choose: None,
                        until: PlayUntil::EndOfTurn,
                        free: true,
                        cast_only: true,
                        terms: PlayTerms {
                            spells: Some(instant_or_sorcery_spell()),
                            ..Default::default()
                        },
                    },
                ]),
            )
            .with_text("−8: Exile the top eight cards of your library. You may cast instant and sorcery spells from among them this turn without paying their mana costs."),
        ),
    )
}
