use crate::helpers::you_control_one;
use crate::ids::SO_SHINY;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// So Shiny: Enchant creature
// When this Aura enters, if you control a token, tap enchanted creature, then scry 2.
// Enchanted creature doesn't untap during its controller's untap step.
pub fn card() -> CardDefinition {
    CardDefinition::aura(SO_SHINY, "So Shiny", "{2}{U}", ObjectFilter::creature())
        .with_ability(
            // Rule 603.4: checked as it enters and as the ability resolves.
            Ability::triggered_if(
                Trigger::this_enters(),
                you_control_one(ObjectFilter::permanent().token(true)),
                vec![],
                Effect::seq(vec![Effect::Tap(Objects::Attached), Effect::scry(2)]),
            )
            .with_text(
                "When this Aura enters, if you control a token, tap enchanted creature, then scry 2.",
            ),
        )
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::DoesntUntap,
        }))
}
