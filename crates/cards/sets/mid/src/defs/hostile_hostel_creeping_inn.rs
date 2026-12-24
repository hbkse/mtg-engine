use crate::helpers::*;
use crate::ids::HOSTILE_HOSTEL_CREEPING_INN;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, Quantity,
    RestDestination,
};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::target::ObjectFilter;

// Hostile Hostel: {T}: Add {C}.
// {1}, {T}, Sacrifice a creature: Put a soul counter on this land. Then if there are three or more soul counters on it, remove those counters, transform it, then untap it. Activate only as a sorcery.
// // Creeping Inn: Whenever this creature attacks, you may exile a creature card from your graveyard. If you do, each opponent loses X life and you gain X life, where X is the number of creature cards exiled with this creature.
// {4}: This creature phases out.
pub fn card() -> CardDefinition {
    let souls = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(named("soul")),
    };
    let exiled_creatures = || {
        count(
            ObjectFilter::card_in_exile()
                .with_type(CardType::Creature)
                .exiled_with_source(),
        )
    };
    CardDefinition::land(HOSTILE_HOSTEL_CREEPING_INN, "Hostile Hostel")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated_sorcery(
                vec![
                    mana("{1}"),
                    Cost::Tap,
                    Cost::SacrificeMatching(creatures_you_control()),
                ],
                vec![],
                Effect::seq(vec![
                    put_counters(Objects::This, named("soul"), 1),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: souls(),
                            n: 3,
                        },
                        Effect::seq(vec![
                            Effect::RemoveCounters {
                                from: Objects::This,
                                counter: named("soul"),
                                count: souls(),
                            },
                            Effect::Transform(Objects::This),
                            Effect::Untap(Objects::This),
                        ]),
                    ),
                ]),
            )
            .with_text("{1}, {T}, Sacrifice a creature: Put a soul counter on this land. Then if there are three or more soul counters on it, remove those counters, transform it, then untap it. Activate only as a sorcery."),
        )
        .with_back_face(
            CardDefinition::creature(
                HOSTILE_HOSTEL_CREEPING_INN,
                "Creeping Inn",
                "",
                &["Horror", "Construct"],
                3,
                7,
            )
            .also_type(CardType::Artifact)
            .with_color_indicator(&[Color::Black])
            .with_ability(
                Ability::triggered(
                    Trigger::this_attacks(),
                    vec![],
                    Effect::Optional {
                        effect: Box::new(Effect::seq(vec![
                            Effect::ChooseCards {
                                chooser: PlayerRef::Controller,
                                from: CardSource::Graveyard,
                                filter: creature_card_in_your_graveyard(),
                                min: 1,
                                max: 1,
                                destination: CardDestination::ExileWithSource,
                                rest: RestDestination::Stay,
                                together: vec![],
                            }.named("taken"),
                            Effect::when(
                                Condition::AmountAtLeast {
                                    amount: Amount::named("taken"),
                                    n: 1,
                                },
                                Effect::seq(vec![
                                    Effect::LoseLife {
                                        player: PlayerRef::EachOpponent,
                                        amount: exiled_creatures(),
                                    },
                                    Effect::GainLife {
                                        player: PlayerRef::Controller,
                                        amount: exiled_creatures(),
                                    },
                                ]),
                            ),
                        ])),
                    },
                )
                .with_text("Whenever this creature attacks, you may exile a creature card from your graveyard. If you do, each opponent loses X life and you gain X life, where X is the number of creature cards exiled with this creature."),
            )
            .with_ability(
                Ability::activated(
                    vec![mana("{4}")],
                    vec![],
                    Effect::phase_out(Objects::This),
                )
                .with_text("{4}: This creature phases out."),
            ),
        )
}
