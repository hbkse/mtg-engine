use crate::helpers::*;
use crate::ids::UNQUENCHABLE_THIRST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Unquenchable Thirst: Enchant creature
// When this Aura enters, if you control a Desert or there is a Desert card in your graveyard, tap enchanted creature.
// Enchanted creature doesn't untap during its controller's untap step.
pub fn card() -> CardDefinition {
    CardDefinition::aura(UNQUENCHABLE_THIRST, "Unquenchable Thirst", "{1}{U}", ObjectFilter::creature())
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::Any(vec![
        control_at_least(ObjectFilter::permanent().subtype("Desert"), 1),
        Condition::AmountAtLeast {
            amount: count(ObjectFilter::card_in_graveyard().you_own().subtype("Desert")),
            n: 1,
        },
    ]),
                vec![],
                Effect::Tap(Objects::Attached),
            )
            .with_text("When this Aura enters, if you control a Desert or there is a Desert card in your graveyard, tap enchanted creature."),
        )
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::DoesntUntap,
        }))
}
