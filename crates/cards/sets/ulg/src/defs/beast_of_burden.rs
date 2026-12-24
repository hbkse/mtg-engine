use crate::helpers::*;
use crate::ids::BEAST_OF_BURDEN;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::target::ObjectFilter;

// Beast of Burden: Beast of Burden's power and toughness are each equal to the number of creatures on the battlefield.
pub fn card() -> CardDefinition {
    let creatures = || count(ObjectFilter::creature());
    CardDefinition::creature(BEAST_OF_BURDEN, "Beast of Burden", "{6}", &["Golem"], 0, 0)
        .also_type(Artifact)
        .star_pt(true, true)
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: creatures(),
                toughness: creatures(),
            },
        ))
}
