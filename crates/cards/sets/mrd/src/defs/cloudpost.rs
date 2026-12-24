use crate::helpers::*;
use crate::ids::CLOUDPOST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::ManaProduce;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Cloudpost: This land enters tapped.
// {T}: Add {C} for each Locus on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::land(CLOUDPOST, "Cloudpost")
        .with_subtypes(&["Locus"])
        .with_ability(Ability::enters_tapped())
        .with_ability(
            tap_mana_ability(Effect::produce(ManaProduce::Per {
                mana: ManaType::Colorless,
                filter: ObjectFilter::permanent().subtype("Locus"),
            }))
            .with_text("{T}: Add {C} for each Locus on the battlefield."),
        )
}
