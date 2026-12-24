use crate::helpers::*;
use crate::ids::SORIN_OF_HOUSE_MARKOV_SORIN_RAVENOUS_NEONATE;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Sorin of House Markov: Lifelink
// Extort (Whenever you cast a spell, you may pay {W/B}. If you do, each opponent loses 1 life and you gain that much life.)
// At the beginning of each of your postcombat main phases, if you gained 3 or more life this turn, exile Sorin, then return him to the battlefield transformed under his owner's control.
// // Sorin, Ravenous Neonate: Extort (Whenever you cast a spell, you may pay {W/B}. If you do, each opponent loses 1 life and you gain that much life.)
// +2: Create a Food token.
// −1: Sorin deals damage equal to the amount of life you gained this turn to any target.
// −6: Gain control of target creature. It becomes a Vampire in addition to its other types. Put a lifelink counter on it if you control a white permanent other than that creature or Sorin.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SORIN_OF_HOUSE_MARKOV_SORIN_RAVENOUS_NEONATE,
        "Sorin of House Markov",
        "{1}{B}",
        &["Human", "Noble"],
        1,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(Ability::extort())
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::PostcombatMain, Who::You),
            Condition::AmountAtLeast {
                amount: Amount::life_gained_this_turn(),
                n: 3,
            },
            vec![],
            // Rule 712.11a; "him" is the permanent, not a card he became
            // after leaving (400.7).
            Effect::seq(vec![
                Effect::exile(Objects::Matching(ObjectFilter::attached_self())).named("exiled"),
                Effect::put_onto_battlefield_transformed(
                    Objects::named("exiled"),
                    PlayerRef::OwnerOfThis,
                    None,
                ),
            ]),
        )
        .with_text("At the beginning of each of your postcombat main phases, if you gained 3 or more life this turn, exile Sorin, then return him to the battlefield transformed under his owner's control."),
    )
    .with_back_face(
        CardDefinition::planeswalker(
            SORIN_OF_HOUSE_MARKOV_SORIN_RAVENOUS_NEONATE,
            "Sorin, Ravenous Neonate",
            "",
            "Sorin",
            3,
        )
        .legendary()
        // Rule 204: its color indicator.
        .with_color_indicator(&[Color::White, Color::Black])
        .with_ability(Ability::extort())
        .with_ability(
            Ability::loyalty(
                2,
                vec![],
                Effect::create_tokens(token("mh3", token_ids::FOOD), 1),
            )
            .with_text("+2: Create a Food token."),
        )
        .with_ability(
            Ability::loyalty(
                -1,
                vec![TargetSpec::any_target()],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::life_gained_this_turn(),
                },
            )
            .with_text("−1: Sorin deals damage equal to the amount of life you gained this turn to any target."),
        )
        .with_ability(
            Ability::loyalty(
                -6,
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    // Rule 611.2a: neither has a duration.
                    Effect::GainControl {
                        what: Objects::Target(0),
                        player: PlayerRef::Controller,
                        until_end_of_turn: false,
                    },
                    Effect::Continuous {
                        what: Objects::Target(0),
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            add_subtypes: strings(&["Vampire"]),
                            ..Default::default()
                        }),
                        until_end_of_turn: false,
                    },
                    Effect::when(
                        you_control_one(
                            ObjectFilter::permanent()
                                .color(Color::White)
                                .other()
                                .other_than_target(0),
                        ),
                        put_counters(Objects::Target(0), named("lifelink"), 1),
                    ),
                ]),
            )
            .with_text("−6: Gain control of target creature. It becomes a Vampire in addition to its other types. Put a lifelink counter on it if you control a white permanent other than that creature or Sorin."),
        ),
    )
}
