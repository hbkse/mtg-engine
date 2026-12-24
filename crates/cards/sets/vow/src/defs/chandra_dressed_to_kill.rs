use crate::helpers::*;
use crate::ids::CHANDRA_DRESSED_TO_KILL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::target::*;

// Chandra, Dressed to Kill: +1: Add {R}. Chandra deals 1 damage to up to one target player or planeswalker.
// +1: Exile the top card of your library. If it's red, you may cast it this turn.
// −7: Exile the top five cards of your library. You may cast red spells from among them this turn. You get an emblem with "Whenever you cast a red spell, this emblem deals X damage to any target, where X is the amount of mana spent to cast that spell."
pub fn card() -> CardDefinition {
    let exile_top = |n: i32| {
        Effect::exile(Objects::TopOfLibrary {
            of: PlayerRef::Controller,
            count: Box::new(Amount::Fixed(n)),
        })
    };
    CardDefinition::planeswalker(CHANDRA_DRESSED_TO_KILL, "Chandra, Dressed to Kill", "{1}{R}{R}", "Chandra", 4)
        .legendary()
        .with_ability(
            Ability::loyalty(
                1,
                vec![TargetSpec::player_or_planeswalker().optional()],
                Effect::seq(vec![Effect::add_mana(ManaType::Red), Effect::damage(1, 0)]),
            )
            .with_text("+1: Add {R}. Chandra deals 1 damage to up to one target player or planeswalker."),
        )
        .with_ability(
            Ability::loyalty(
                1,
                vec![],
                Effect::seq(vec![
                    exile_top(1).named("exiled"),
                    Effect::when(
                        Condition::Matches {
                            what: Objects::named("exiled"),
                            filter: ObjectFilter::in_zone(FilterZone::Any).color(Color::Red),
                        },
                        Effect::MayPlay {
                            what: Objects::named("exiled"),
                            choose: None,
                            until: PlayUntil::EndOfTurn,
                            free: false,
                            cast_only: true,
                            terms: PlayTerms::default(),
                        },
                    ),
                ]),
            )
            .with_text("+1: Exile the top card of your library. If it's red, you may cast it this turn."),
        )
        .with_ability(
            Ability::loyalty(
                -7,
                vec![],
                Effect::seq(vec![
                    exile_top(5).named("exiled"),
                    Effect::MayPlay {
                        what: Objects::Matching(
                            ObjectFilter::card_in_exile().color(Color::Red).among(Objects::named("exiled")),
                        ),
                        choose: None,
                        until: PlayUntil::EndOfTurn,
                        free: false,
                        cast_only: true,
                        terms: PlayTerms::default(),
                    },
                    Effect::CreateEmblem {
                        player: PlayerRef::Controller,
                        abilities: vec![Ability::triggered(
                            Trigger::casts(Who::You, ObjectFilter::spell().color(Color::Red)),
                            vec![TargetSpec::any_target()],
                            Effect::DealDamage {
                                from: Objects::This,
                                to: DamageTo::Target(0),
                                amount: mana_spent_on(Objects::Triggering),
                            },
                        )
                        .with_text("Whenever you cast a red spell, this emblem deals X damage to any target, where X is the amount of mana spent to cast that spell.")],
                    },
                ]),
            )
            .with_text("−7: Exile the top five cards of your library. You may cast red spells from among them this turn. You get an emblem with \"Whenever you cast a red spell, this emblem deals X damage to any target, where X is the amount of mana spent to cast that spell.\""),
        )
}
