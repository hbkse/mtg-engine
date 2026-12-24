use crate::helpers::*;
use crate::ids::WATERBENDER_ASCENSION;
use mtg_engine_core::ability::{Ability, Cost, DamageRecipient, Restriction, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Waterbender Ascension: Whenever a creature you control deals combat damage to a player, put a quest counter on this enchantment. Then if it has four or more quest counters on it, draw a card.
// Waterbend {4}: Target creature can't be blocked this turn. (While paying a waterbend cost, you can tap your artifacts and creatures to help. Each one pays for {1}.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(WATERBENDER_ASCENSION, "Waterbender Ascension", "{1}{U}")
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    creatures_you_control(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                Effect::seq(vec![
                    put_counters(Objects::This, named("quest"), 1),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::Quantity {
                                of: Objects::This,
                                what: Quantity::Counters(named("quest")),
                            },
                            n: 4,
                        },
                        Effect::draw(1),
                    ),
                ]),
            )
            .with_text("Whenever a creature you control deals combat damage to a player, put a quest counter on this enchantment. Then if it has four or more quest counters on it, draw a card."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::waterbend("{4}")],
                vec![TargetSpec::creature()],
                Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
            )
            .with_text("Waterbend {4}: Target creature can't be blocked this turn."),
        )
}
