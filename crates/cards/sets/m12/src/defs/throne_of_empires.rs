use crate::helpers::*;
use crate::ids::THRONE_OF_EMPIRES;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Throne of Empires: {1}, {T}: Create a 1/1 white Soldier creature token. Create five of those tokens instead if you control artifacts named Crown of Empires and Scepter of Empires.
pub fn card() -> CardDefinition {
    let artifact_named = |name| ObjectFilter::permanent().with_type(Artifact).named(name);
    let soldiers = |n| Effect::create_tokens(token("m12", token_ids::SOLDIER_1_1_WHITE), n);
    CardDefinition::artifact(THRONE_OF_EMPIRES, "Throne of Empires", "{4}").with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            vec![],
            // "Instead": whether you control both is checked as it
            // resolves (608.2c).
            Effect::if_else(
                Condition::All(vec![
                    control_at_least(artifact_named("Crown of Empires"), 1),
                    control_at_least(artifact_named("Scepter of Empires"), 1),
                ]),
                soldiers(5),
                soldiers(1),
            ),
        )
        .with_text("{1}, {T}: Create a 1/1 white Soldier creature token. Create five of those tokens instead if you control artifacts named Crown of Empires and Scepter of Empires."),
    )
}
