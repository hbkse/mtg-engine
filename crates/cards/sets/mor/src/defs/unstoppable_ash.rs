use crate::helpers::*;
use crate::ids::UNSTOPPABLE_ASH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Unstoppable Ash: Trample
// Champion a Treefolk or Warrior (When this enters, sacrifice it unless you exile another Treefolk or Warrior you control. When this leaves the battlefield, that card returns to the battlefield.)
// Whenever a creature you control becomes blocked, it gets +0/+5 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNSTOPPABLE_ASH,
        "Unstoppable Ash",
        "{3}{G}",
        &["Treefolk", "Warrior"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Trample])
    .champion(
        ObjectFilter::permanent()
            .subtype("Treefolk")
            .subtype("Warrior"),
        "a Treefolk or Warrior",
    )
    .with_ability(
        Ability::triggered(
            Trigger::BecomesBlocked {
                what: creatures_you_control(),
                each_creature: false,
                by: None,
            },
            vec![],
            Effect::Pump {
                what: Objects::Triggering,
                power: Amount::Fixed(0),
                toughness: Amount::Fixed(5),
            },
        )
        .with_text(
            "Whenever a creature you control becomes blocked, it gets +0/+5 until end of turn.",
        ),
    )
}
