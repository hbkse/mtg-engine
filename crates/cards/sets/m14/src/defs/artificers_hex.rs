use crate::helpers::count;
use crate::ids::ARTIFICERS_HEX;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Artificer's Hex: Enchant Equipment
// At the beginning of your upkeep, if enchanted Equipment is attached to a creature, destroy that creature.
pub fn card() -> CardDefinition {
    // Rules 301.5 / 303.4: the creature the enchanted Equipment is attached
    // to (an attachment chain).
    let equipped = || ObjectFilter::creature().has_attached(ObjectFilter::attached());
    CardDefinition::enchantment(ARTIFICERS_HEX, "Artificer's Hex", "{B}")
        .with_subtypes(&["Aura"])
        .with_ability(Ability::Enchant(ObjectFilter::permanent().subtype("Equipment")))
        .with_ability(
            // Rule 603.4: an intervening "if" clause.
            Ability::triggered_if(
                Trigger::your_upkeep(),
                Condition::AmountAtLeast {
                    amount: count(equipped()),
                    n: 1,
                },
                vec![],
                Effect::Destroy(Objects::Matching(equipped())),
            )
            .with_text("At the beginning of your upkeep, if enchanted Equipment is attached to a creature, destroy that creature."),
        )
}
