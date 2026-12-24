use crate::helpers::*;
use crate::ids::LOCKED_IN_THE_CEMETERY;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Locked in the Cemetery: Enchant creature
// When this Aura enters, if there are five or more cards in your graveyard, tap enchanted creature.
// Enchanted creature doesn't untap during its controller's untap step.
pub fn card() -> CardDefinition {
    CardDefinition::aura(LOCKED_IN_THE_CEMETERY, "Locked in the Cemetery", "{1}{U}", ObjectFilter::creature())
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::AmountAtLeast {
                    amount: count(ObjectFilter::card_in_graveyard().you_own()),
                    n: 5,
                },
                vec![],
                Effect::Tap(Objects::Attached),
            )
            .with_text("When this Aura enters, if there are five or more cards in your graveyard, tap enchanted creature."),
        )
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::DoesntUntap,
        }))
}
