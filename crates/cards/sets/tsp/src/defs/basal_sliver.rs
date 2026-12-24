use crate::helpers::*;
use crate::ids::BASAL_SLIVER;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Basal Sliver: All Slivers have "Sacrifice this permanent: Add {B}{B}."
pub fn card() -> CardDefinition {
    CardDefinition::creature(BASAL_SLIVER, "Basal Sliver", "{2}{B}", &["Sliver"], 2, 2)
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::permanent().subtype("Sliver"),
            // A granted mana ability (rule 605.1a).
            ability: Box::new(mana_ability(
                vec![Cost::SacrificeThis],
                Effect::produce(ManaProduce::Fixed(vec![ManaType::Black, ManaType::Black])),
            )),
        }))
}
