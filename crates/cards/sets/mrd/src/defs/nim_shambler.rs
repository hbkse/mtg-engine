use crate::helpers::*;
use crate::ids::NIM_SHAMBLER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Nim Shambler: This creature gets +1/+0 for each artifact you control.
// Sacrifice a creature: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NIM_SHAMBLER, "Nim Shambler", "{2}{B}{B}", &["Zombie"], 2, 1)
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: artifacts_you_control(),
            toughness: Amount::Fixed(0),
        }))
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeMatching(ObjectFilter::creature())],
                vec![],
                Effect::regenerate(Objects::This),
            )
            .with_text("Sacrifice a creature: Regenerate this creature."),
        )
}
