use crate::helpers::*;
use crate::ids::QUEENS_DIAMOND;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaRestriction;
use mtg_engine_core::target::ObjectFilter;

// Queen's Diamond: {T}: Choose a color. Add one mana of that color for each charge counter on Queen's Diamond. Spend this mana only to cast your commander.
// Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 8+.)
// 8+ | Flying, vigilance, haste
pub fn card() -> CardDefinition {
    CardDefinition::artifact(QUEENS_DIAMOND, "Queen's Diamond", "{4}")
        .legendary()
        .with_subtypes(&["Spacecraft"])
        .with_pt(5, 5)
        .with_ability(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::ChoiceCounted {
                options: all_colors(),
                count: charge_counters(),
            },
            // Rule 903.3: your commander is the one you own.
            restriction: Some(ManaRestriction {
                spells: Some(ObjectFilter::spell().commander().you_own()),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        }))
        .with_ability(Ability::station())
        .station_symbol(
            8,
            vec![
                Ability::Keyword(Keyword::Flying),
                Ability::Keyword(Keyword::Vigilance),
                Ability::Keyword(Keyword::Haste),
            ],
            true,
        )
}
