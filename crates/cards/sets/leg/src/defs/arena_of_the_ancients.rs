use crate::ids::ARENA_OF_THE_ANCIENTS;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Arena of the Ancients: Legendary creatures don't untap during their controllers' untap steps.
// When this artifact enters, tap all legendary creatures.
pub fn card() -> CardDefinition {
    let legends = || ObjectFilter::creature().supertype(Supertype::Legendary);
    CardDefinition::artifact(ARENA_OF_THE_ANCIENTS, "Arena of the Ancients", "{3}")
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: legends(),
            restriction: Restriction::DoesntUntap,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::Tap(Objects::Matching(legends())),
            )
            .with_text("When this artifact enters, tap all legendary creatures."),
        )
}
