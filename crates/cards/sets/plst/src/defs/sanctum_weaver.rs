use crate::helpers::*;
use crate::ids::SANCTUM_WEAVER;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::target::ObjectFilter;

// Sanctum Weaver: {T}: Add X mana of any one color, where X is the number of enchantments you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SANCTUM_WEAVER, "Sanctum Weaver", "{1}{G}", &["Dryad"], 0, 2)
        .also_type(CardType::Enchantment)
        .with_ability(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::ChoiceCounted {
                options: all_colors(),
                count: count(
                    ObjectFilter::permanent()
                        .with_type(CardType::Enchantment)
                        .you_control(),
                ),
            },
            restriction: None,
            rider: None,
            persistent: false,
        }))
}
