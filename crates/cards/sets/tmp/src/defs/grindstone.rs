use crate::helpers::*;
use crate::ids::GRINDSTONE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Grindstone: {3}, {T}: Target player mills two cards. If two cards that share a color were milled this way, repeat this process.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GRINDSTONE, "Grindstone", "{1}")
        // Rule 608.2c: repeated while the two cards milled share a color (105.1).
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap],
                vec![TargetSpec::player()],
                Effect::RepeatWhile {
                    effect: Box::new(
                        Effect::Mill {
                            player: PlayerRef::Target(0),
                            count: Amount::Fixed(2),
                        }
                        .named("milled"),
                    ),
                    condition: Condition::AmountAtLeast {
                        amount: Amount::Aggregate {
                            over: Objects::Matching(
                                ObjectFilter::in_zone(FilterZone::Any)
                                    .among(Objects::named("milled")),
                            ),
                            what: Aggregate::GreatestNumberSharingAColor,
                        },
                        n: 2,
                    },
                },
            )
            .with_text("{3}, {T}: Target player mills two cards. If two cards that share a color were milled this way, repeat this process."),
        )
}
