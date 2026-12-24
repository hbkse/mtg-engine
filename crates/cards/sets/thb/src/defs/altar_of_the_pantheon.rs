use crate::helpers::*;
use crate::ids::ALTAR_OF_THE_PANTHEON;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::target::ObjectFilter;

// Altar of the Pantheon: Your devotion to each color and each combination of colors is increased by one.
// {T}: Add one mana of any color. If you control a God, a Demigod, or a legendary enchantment, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ALTAR_OF_THE_PANTHEON, "Altar of the Pantheon", "{3}")
        // Rule 700.5a.
        .with_ability(Ability::Static(StaticAbility::DevotionModifier(1)))
        .with_ability(tap_mana_ability(Effect::seq(vec![
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
            Effect::when(
                control_at_least(
                    ObjectFilter::permanent().any_of(vec![
                        ObjectFilter::permanent().subtype("God"),
                        ObjectFilter::permanent().subtype("Demigod"),
                        ObjectFilter::permanent()
                            .supertype(Supertype::Legendary)
                            .with_type(CardType::Enchantment),
                    ]),
                    1,
                ),
                Effect::gain_life(1),
            ),
        ])))
}
