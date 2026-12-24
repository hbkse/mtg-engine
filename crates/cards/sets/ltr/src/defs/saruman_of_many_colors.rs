use crate::helpers::*;
use crate::ids::SARUMAN_OF_MANY_COLORS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Saruman of Many Colors: Ward—Discard an enchantment, instant, or sorcery card.
// Whenever you cast your second spell each turn, each opponent mills two cards. When one or more cards are milled this way, exile target enchantment, instant, or sorcery card with equal or lesser mana value than that spell from an opponent's graveyard. Copy the exiled card. You may cast the copy without paying its mana cost.
pub fn card() -> CardDefinition {
    let types = [CardType::Enchantment, CardType::Instant, CardType::Sorcery];
    CardDefinition::creature(
        SARUMAN_OF_MANY_COLORS,
        "Saruman of Many Colors",
        "{3}{W}{U}{B}",
        &["Avatar", "Wizard"],
        5,
        4,
    )
    .legendary()
    .with_ability(Ability::ward_with(
        ResolutionCost::DiscardMatching {
            filter: ObjectFilter::card_in_hand().any_type(&types),
        },
        "Discard an enchantment, instant, or sorcery card.",
    ))
    .with_ability(
        Ability::triggered(
            Trigger::casts_nth(Who::You, ObjectFilter::spell(), 2),
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::EachOpponent,
                    count: Amount::Fixed(2),
                }
                .named("milled"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("milled"),
                        n: 1,
                    },
                    // Rule 603.12: a reflexive triggered ability.
                    Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::object(
                            ObjectFilter::card_in_graveyard()
                                .opponent_controls()
                                .any_type(&types)
                                .max_mana_value_amount(that_spells_mana_value()),
                        )],
                        effect: Box::new(Effect::seq(vec![
                            Effect::exile(Objects::Target(0)).named("exiled"),
                            // Rule 707.12: the copy is cast as this resolves
                            // (declining the cast is declining the copy).
                            Effect::Optional {
                                effect: Box::new(Effect::cast_copy_of(
                                    Objects::named("exiled"),
                                    true,
                                )),
                            },
                        ])),
                    },
                ),
            ]),
        )
        .with_text("Whenever you cast your second spell each turn, each opponent mills two cards. When one or more cards are milled this way, exile target enchantment, instant, or sorcery card with equal or lesser mana value than that spell from an opponent's graveyard. Copy the exiled card. You may cast the copy without paying its mana cost."),
    )
}
