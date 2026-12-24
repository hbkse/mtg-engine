use crate::helpers::*;
use crate::ids::ELEMENTALISTS_PALETTE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::*;

// Elementalist's Palette: Whenever you cast a spell with {X} in its mana cost, put two charge counters on this artifact.
// {T}: Add one mana of any color.
// {T}: Add {C} for each charge counter on this artifact. Spend this mana only on costs that contain {X}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ELEMENTALISTS_PALETTE, "Elementalist's Palette", "{3}")
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, ObjectFilter::spell().x_in_mana_cost()),
                vec![],
                put_counters(Objects::This, named("charge"), 2),
            )
            .with_text("Whenever you cast a spell with {X} in its mana cost, put two charge counters on this artifact."),
        )
        .with_ability(tap_mana_ability(Effect::produce(ManaProduce::Choice {
            options: all_colors(),
            count: 1,
        })))
        // Rules 106.6 / 107.3.
        .with_ability(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::ChoiceCounted {
                options: vec![ManaType::Colorless],
                count: charge_counters(),
            },
            restriction: Some(ManaRestriction::only_costs_with_x()),
            rider: None,
            persistent: false,
        }))
}
