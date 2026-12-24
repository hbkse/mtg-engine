use crate::helpers::*;
use crate::ids::TENDO_ICE_BRIDGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::ManaProduce;
use mtg_engine_core::mana::ManaType::Colorless;
use mtg_engine_core::target::ObjectFilter;

// Tendo Ice Bridge: This land enters with a charge counter on it.
// {T}: Add {C}.
// {T}, Remove a charge counter from this land: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::land(TENDO_ICE_BRIDGE, "Tendo Ice Bridge")
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: named("charge"),
            count: Amount::Fixed(1),
            condition: None,
        }))
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(Ability::mana_ability(
            vec![
                Cost::Tap,
                Cost::RemoveCounters {
                    counter: named("charge"),
                    count: 1,
                },
            ],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
        ))
}
