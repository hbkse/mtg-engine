use crate::helpers::*;
use crate::ids::NECTAR_FAERIE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Nectar Faerie: Flying
// {B}, {T}: Target Faerie or Elf gains lifelink until end of turn. (Damage dealt by the creature also causes its controller to gain that much life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NECTAR_FAERIE,
        "Nectar Faerie",
        "{1}{B}",
        &["Faerie", "Wizard"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{B}"), Cost::Tap],
            // Rule 109.2: any Faerie or Elf permanent.
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Faerie").subtype("Elf"),
            )],
            Effect::gain_keyword(Objects::Target(0), Keyword::Lifelink),
        )
        .with_text("{B}, {T}: Target Faerie or Elf gains lifelink until end of turn."),
    )
}
