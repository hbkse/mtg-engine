use crate::helpers::*;
use crate::ids::REAPER_KING;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Reaper King: ({2/W} can be paid with any two mana or with {W}. This card's mana value is 10.)
// Other Scarecrow creatures you control get +1/+1.
// Whenever another Scarecrow you control enters, destroy target permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REAPER_KING,
        "Reaper King",
        "{2/W}{2/U}{2/B}{2/R}{2/G}",
        &["Scarecrow"],
        6,
        6,
    )
    .legendary()
    .also_type(CardType::Artifact)
    .with_ability(Ability::anthem(
        creatures_you_control().subtype("Scarecrow").other(),
        1,
        1,
    ))
    .with_ability(
        Ability::triggered(
            // Rule 109.2: "Scarecrow" alone is any permanent with the subtype.
            Trigger::enters(
                ObjectFilter::permanent()
                    .subtype("Scarecrow")
                    .you_control()
                    .other(),
            ),
            vec![TargetSpec::object(ObjectFilter::permanent())],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("Whenever another Scarecrow you control enters, destroy target permanent."),
    )
}
