use crate::ids::DETENTION_CHARIOT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Detention Chariot: When this Vehicle enters, exile target artifact or creature an opponent controls until this Vehicle leaves the battlefield.
// Crew 3 (Tap any number of creatures you control with total power 3 or more: This Vehicle becomes an artifact creature until end of turn.)
// Cycling {W} ({W}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DETENTION_CHARIOT, "Detention Chariot", "{4}{W}{W}")
        .with_subtypes(&["Vehicle"])
        .with_pt(6, 6)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .any_of(vec![
                            ObjectFilter::creature(),
                            ObjectFilter::permanent().with_type(mtg_engine_core::card::CardType::Artifact),
                        ])
                        .opponent_controls(),
                )],
                Effect::Exile {
                    what: Objects::Target(0),
                    until_source_leaves: true,
                },
            )
            .with_text("When this Vehicle enters, exile target artifact or creature an opponent controls until this Vehicle leaves the battlefield."),
        )
        .with_ability(Ability::crew(3))
        .with_ability(Ability::cycling("{W}"))
}
