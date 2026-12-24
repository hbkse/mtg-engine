use crate::helpers::*;
use crate::ids::SAVAEN_ELVES;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Savaen Elves: {G}{G}, {T}: Destroy target Aura attached to a land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SAVAEN_ELVES, "Savaen Elves", "{G}", &["Elf"], 1, 1).with_ability(
        Ability::activated(
            vec![mana("{G}{G}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .subtype("Aura")
                    .attached_to(ObjectFilter::permanent().with_type(CardType::Land)),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{G}{G}, {T}: Destroy target Aura attached to a land."),
    )
}
