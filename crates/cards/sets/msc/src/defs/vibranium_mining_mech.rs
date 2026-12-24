use crate::helpers::*;
use crate::ids::VIBRANIUM_MINING_MECH;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Trample, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Vibranium Mining Mech: Trample
// Whenever this Vehicle enters or attacks, create a tapped Vibranium token. (It's an artifact with indestructible and "{T}: Add {C}. This mana can't be spent to cast a nonartifact spell.")
// {2}: This Vehicle gets +1/+0 until end of turn.
// Crew 2
pub fn card() -> CardDefinition {
    CardDefinition::artifact(VIBRANIUM_MINING_MECH, "Vibranium Mining Mech", "{4}")
        .with_subtypes(&["Vehicle"])
        .with_pt(6, 6)
        .with_keywords(&[Trample])
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
                vec![],
                Effect::create_tokens(token("msc", token_ids::VIBRANIUM), 1).tapped(),
            )
            .with_text("Whenever this Vehicle enters or attacks, create a tapped Vibranium token."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}")],
                vec![],
                // It applies to the Vehicle whether or not it's a creature yet
                // (rule 301.7a: a Vehicle has its printed power anyway).
                Effect::Continuous {
                    what: Objects::This,
                    kind: ContinuousEffectKind::ModifyPowerToughness {
                        power: 1,
                        toughness: 0,
                    },
                    until_end_of_turn: true,
                },
            )
            .with_text("{2}: This Vehicle gets +1/+0 until end of turn."),
        )
        .with_ability(Ability::crew(2))
}
