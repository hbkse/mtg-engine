use crate::helpers::*;
use crate::ids::BATTERED_GOLEM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Battered Golem: This creature doesn't untap during your untap step.
// Whenever an artifact enters, you may untap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BATTERED_GOLEM, "Battered Golem", "{3}", &["Golem"], 3, 2)
        .also_type(CardType::Artifact)
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::DoesntUntap,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::enters(artifact()),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::Untap(Objects::This)),
                },
            )
            .with_text("Whenever an artifact enters, you may untap this creature."),
        )
}
