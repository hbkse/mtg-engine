use crate::ids::MYSTERIOUS_LIMOUSINE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mysterious Limousine: Whenever this Vehicle enters or attacks, exile up to one other target creature until this Vehicle leaves the battlefield. If a creature is put into exile this way, return each other card exiled with this Vehicle to the battlefield under its owner's control.
// Crew 2
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MYSTERIOUS_LIMOUSINE, "Mysterious Limousine", "{3}{W}{W}")
        .with_subtypes(&["Vehicle"])
        .with_pt(4, 4)
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::this_enters(),
                    Trigger::attacks(ObjectFilter::attached_self()),
                ]),
                vec![TargetSpec::creature().other().optional()],
                Effect::seq(vec![
                    Effect::Exile {
                        what: Objects::Target(0),
                        until_source_leaves: true,
                    }.named("exiled"),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("exiled"),
                            n: 1,
                        },
                        Effect::PutOntoBattlefield {
                            what: Objects::Matching(
                                ObjectFilter::card_in_exile()
                                    .exiled_with_source()
                                    .other_than(Objects::named("exiled")),
                            ),
                            owner_controls: true,
                            under: None,
                            attached_to: None,
                            tapped: false,
                            counters: vec![],
                        },
                    ),
                ]),
            )
            .with_text("Whenever this Vehicle enters or attacks, exile up to one other target creature until this Vehicle leaves the battlefield. If a creature is put into exile this way, return each other card exiled with this Vehicle to the battlefield under its owner's control."),
        )
        .with_ability(Ability::crew(2))
}
