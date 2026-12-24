use crate::helpers::*;
use crate::ids::BRASS_MAN;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Brass Man: This creature doesn't untap during your untap step.
// At the beginning of your upkeep, you may pay {1}. If you do, untap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BRASS_MAN, "Brass Man", "{1}", &["Construct"], 1, 3)
        .also_type(Artifact)
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::DoesntUntap,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{1}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::Untap(Objects::This))),
                    otherwise: None,
                },
            )
            .with_text(
                "At the beginning of your upkeep, you may pay {1}. If you do, untap this creature.",
            ),
        )
}
