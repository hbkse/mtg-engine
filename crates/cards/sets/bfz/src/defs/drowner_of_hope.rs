use crate::helpers::*;
use crate::ids::DROWNER_OF_HOPE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Drowner of Hope: Devoid (This card has no color.)
// When this creature enters, create two 1/1 colorless Eldrazi Scion creature tokens. They have "Sacrifice this token: Add {C}."
// Sacrifice an Eldrazi Scion: Tap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DROWNER_OF_HOPE, "Drowner of Hope", "{5}{U}", &["Eldrazi"], 5, 5)
        .devoid()
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::create_tokens(token("bfz", token_ids::ELDRAZI_SCION), 2),
            )
            .with_text("When this creature enters, create two 1/1 colorless Eldrazi Scion creature tokens. They have \"Sacrifice this token: Add {C}.\""),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeMatching(
                    // "an Eldrazi Scion": both subtypes.
                    ObjectFilter::creature()
                        .subtype("Eldrazi")
                        .with(Predicate::Subtype(vec!["Scion".into()]))
                        .you_control(),
                )],
                vec![TargetSpec::creature()],
                Effect::Tap(Objects::Target(0)),
            )
            .with_text("Sacrifice an Eldrazi Scion: Tap target creature."),
        )
}
