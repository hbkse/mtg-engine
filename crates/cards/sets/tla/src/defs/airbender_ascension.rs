use crate::helpers::*;
use crate::ids::AIRBENDER_ASCENSION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Airbender Ascension: When this enchantment enters, airbend up to one target creature. (Exile it. While it's exiled, its owner may cast it for {2} rather than its mana cost.)
// Whenever a creature you control enters, put a quest counter on this enchantment.
// At the beginning of your end step, if this enchantment has four or more quest counters on it, exile up to one target creature you control, then return it to the battlefield under its owner's control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(AIRBENDER_ASCENSION, "Airbender Ascension", "{1}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().optional()],
                Effect::airbend(Objects::Target(0)),
            )
            .with_text("When this enchantment enters, airbend up to one target creature. (Exile it. While it's exiled, its owner may cast it for {2} rather than its mana cost.)"),
        )
        .with_ability(
            Ability::triggered(
                Trigger::enters(creatures_you_control()),
                vec![],
                put_counters(Objects::This, named("quest"), 1),
            )
            .with_text(
                "Whenever a creature you control enters, put a quest counter on this enchantment.",
            ),
        )
        // Rule 603.4: an intervening "if", checked as it triggers and as it
        // resolves.
        .with_ability(
            Ability::triggered_if(
                Trigger::your_end_step(),
                Condition::AmountAtLeast {
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(named("quest")),
                    },
                    n: 4,
                },
                vec![TargetSpec::creature().you_control().optional()],
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)).named("exiled"),
                    Effect::PutOntoBattlefield {
                        what: Objects::named("exiled"),
                        owner_controls: true,
                        tapped: false,
                        counters: vec![],
                        under: None,
                        attached_to: None,
                    },
                ]),
            )
            .with_text("At the beginning of your end step, if this enchantment has four or more quest counters on it, exile up to one target creature you control, then return it to the battlefield under its owner's control."),
        )
}
