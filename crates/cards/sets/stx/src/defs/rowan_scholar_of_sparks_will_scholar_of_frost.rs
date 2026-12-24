use crate::helpers::*;
use crate::ids::ROWAN_SCHOLAR_OF_SPARKS_WILL_SCHOLAR_OF_FROST;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rowan, Scholar of Sparks: Instant and sorcery spells you cast cost {1} less to cast.
// +1: Rowan deals 1 damage to each opponent. If you've drawn three or more cards this turn, she deals 3 damage to each opponent instead.
// −4: You get an emblem with "Whenever you cast an instant or sorcery spell, you may pay {2}. If you do, copy that spell. You may choose new targets for the copy."
// // Will, Scholar of Frost: Instant and sorcery spells you cast cost {1} less to cast.
// +1: Up to one target creature has base power and toughness 0/2 until your next turn.
// −3: Draw two cards.
// −7: Exile up to five target permanents. For each permanent exiled this way, its controller creates a 4/4 blue and red Elemental creature token.
pub fn card() -> CardDefinition {
    let discount = || {
        Ability::Static(StaticAbility::CostReduction {
            spells: instant_or_sorcery_spell(),
            amount: 1,
            per: None,
        })
    };
    CardDefinition::planeswalker(
        ROWAN_SCHOLAR_OF_SPARKS_WILL_SCHOLAR_OF_FROST,
        "Rowan, Scholar of Sparks",
        "{2}{R}",
        "Rowan",
        2,
    )
    .legendary()
    .with_ability(discount())
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::if_else(
                Condition::AmountAtLeast {
                    amount: Amount::cards_drawn_this_turn(),
                    n: 3,
                },
                each_opponent_damage(3),
                each_opponent_damage(1),
            ),
        )
        .with_text("+1: Rowan deals 1 damage to each opponent. If you've drawn three or more cards this turn, she deals 3 damage to each opponent instead."),
    )
    .with_ability(
        Ability::loyalty(
            -4,
            vec![],
            Effect::CreateEmblem {
                player: PlayerRef::Controller,
                abilities: vec![Ability::triggered(
                    you_cast_instant_or_sorcery(),
                    vec![],
                    Effect::PayOrElse {
                        payer: PlayerRef::Controller,
                        cost: ResolutionCost::Mana {
                            mana: cost("{2}"),
                            life: 0,
                        },
                        then: Some(Box::new(Effect::copy_spell(Objects::Triggering))),
                        otherwise: None,
                    },
                )
                .with_text("Whenever you cast an instant or sorcery spell, you may pay {2}. If you do, copy that spell. You may choose new targets for the copy.")],
            },
        )
        .with_text("−4: You get an emblem with \"Whenever you cast an instant or sorcery spell, you may pay {2}. If you do, copy that spell. You may choose new targets for the copy.\""),
    )
    .with_modal_back_face(
        CardDefinition::planeswalker(
            ROWAN_SCHOLAR_OF_SPARKS_WILL_SCHOLAR_OF_FROST,
            "Will, Scholar of Frost",
            "{4}{U}",
            "Will",
            4,
        )
        .legendary()
        .with_ability(discount())
        .with_ability(
            Ability::loyalty(
                1,
                vec![TargetSpec::creature().optional()],
                Effect::UntilYourNextTurn(Box::new(Effect::set_base_power_toughness(
                    Objects::Target(0),
                    Amount::Fixed(0),
                    Amount::Fixed(2),
                    true,
                ))),
            )
            .with_text("+1: Up to one target creature has base power and toughness 0/2 until your next turn."),
        )
        .with_ability(
            Ability::loyalty(-3, vec![], Effect::draw(2)).with_text("−3: Draw two cards."),
        )
        .with_ability(
            Ability::loyalty(
                -7,
                (0..5)
                    .map(|_| TargetSpec::object(ObjectFilter::permanent()).optional())
                    .collect(),
                Effect::seq(
                    std::iter::once(Effect::exile(Objects::EachTarget))
                        .chain((0..5).map(|i| {
                            Effect::create_tokens_for(
                                PlayerRef::ControllerOfTarget(i),
                                token("stx", token_ids::ELEMENTAL_4_4_BLUE_RED),
                                Amount::Fixed(1),
                            )
                        }))
                        .collect(),
                ),
            )
            .with_text("−7: Exile up to five target permanents. For each permanent exiled this way, its controller creates a 4/4 blue and red Elemental creature token."),
        ),
    )
}
