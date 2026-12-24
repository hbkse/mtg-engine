use crate::helpers::*;
use crate::ids::NUMBING_DOSE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Numbing Dose: Enchant artifact or creature
// Enchanted permanent doesn't untap during its controller's untap step.
// At the beginning of the upkeep of enchanted permanent's controller, that player loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::aura(NUMBING_DOSE, "Numbing Dose", "{3}{U}{U}", artifact_or_creature())
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::DoesntUntap,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins_of(Step::Upkeep, PlayerRef::ControllerOfAttached),
                vec![],
                Effect::LoseLife {
                    player: PlayerRef::ControllerOfAttached,
                    amount: Amount::Fixed(1),
                },
            )
            .with_text("At the beginning of the upkeep of enchanted permanent's controller, that player loses 1 life."),
        )
}
