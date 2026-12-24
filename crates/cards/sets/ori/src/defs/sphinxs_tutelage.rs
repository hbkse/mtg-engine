use crate::helpers::*;
use crate::ids::SPHINXS_TUTELAGE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sphinx's Tutelage: Whenever you draw a card, target opponent mills two cards. If two nonland cards that share a color were milled this way, repeat this process.
// {5}{U}: Draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SPHINXS_TUTELAGE, "Sphinx's Tutelage", "{2}{U}")
        .with_ability(
            Ability::triggered(
                Trigger::draws(Who::You, None),
                vec![TargetSpec::opponent()],
                // Rule 608.2c: repeated while the round's two milled cards
                // are nonland cards sharing a color (105.1).
                Effect::RepeatWhile {
                    effect: Box::new(Effect::Mill {
                        player: PlayerRef::Target(0),
                        count: Amount::Fixed(2),
                    }.named("milled")),
                    condition: Condition::AmountAtLeast {
                        amount: Amount::Aggregate {
                            over: Objects::Matching(
                                ObjectFilter::in_zone(FilterZone::Any)
                                    .not_type(CardType::Land)
                                    .among(Objects::named("milled")),
                            ),
                            what: Aggregate::GreatestNumberSharingAColor,
                        },
                        n: 2,
                    },
                },
            )
            .with_text("Whenever you draw a card, target opponent mills two cards. If two nonland cards that share a color were milled this way, repeat this process."),
        )
        .with_ability(
            Ability::activated(vec![mana("{5}{U}")], vec![], loot())
                .with_text("{5}{U}: Draw a card, then discard a card."),
        )
}
