use crate::helpers::*;
use crate::ids::MELANCHOLY;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Melancholy: Enchant creature
// When this Aura enters, tap enchanted creature.
// Enchanted creature doesn't untap during its controller's untap step.
// At the beginning of your upkeep, sacrifice this Aura unless you pay {B}.
pub fn card() -> CardDefinition {
    CardDefinition::aura(MELANCHOLY, "Melancholy", "{2}{B}", ObjectFilter::creature())
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::Tap(Objects::Attached),
            )
            .with_text("When this Aura enters, tap enchanted creature."),
        )
        // Rule 502.3.
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::DoesntUntap,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{B}"),
                        life: 0,
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
                },
            )
            .with_text("At the beginning of your upkeep, sacrifice this Aura unless you pay {B}."),
        )
}
