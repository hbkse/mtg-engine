use crate::helpers::*;
use crate::ids::HELGA_SKITTISH_SEER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects, Quantity};
use mtg_engine_core::mana::ManaRestriction;
use mtg_engine_core::target::ObjectFilter;

// Helga, Skittish Seer: Whenever you cast a creature spell with mana value 4 or greater, you draw a card, gain 1 life, and put a +1/+1 counter on Helga.
// {T}: Add X mana of any one color, where X is Helga's power. Spend this mana only to cast creature spells with mana value 4 or greater or creature spells with {X} in their mana costs.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HELGA_SKITTISH_SEER,
        "Helga, Skittish Seer",
        "{G}{W}{U}",
        &["Frog", "Druid"],
        1,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(
                ObjectFilter::spell()
                    .with_type(CardType::Creature)
                    .min_mana_value(4),
            ),
            vec![],
            Effect::seq(vec![
                Effect::draw(1),
                Effect::gain_life(1),
                plus_one_counter_on(Objects::This),
            ]),
        )
        .with_text("Whenever you cast a creature spell with mana value 4 or greater, you draw a card, gain 1 life, and put a +1/+1 counter on Helga."),
    )
    .with_ability(tap_mana_ability(Effect::ProduceMana {
        mana: ManaProduce::ChoiceCounted {
            options: all_colors(),
            count: Amount::Quantity {
                of: Objects::This,
                what: Quantity::Power,
            },
        },
        restriction: Some(ManaRestriction {
            spells: Some(
                ObjectFilter::spell()
                    .with_type(CardType::Creature)
                    .any_of(vec![
                        ObjectFilter::spell().min_mana_value(4),
                        ObjectFilter::spell().x_in_mana_cost(),
                    ]),
            ),
            ..Default::default()
        }),
        rider: None,
        persistent: false,
    }))
}
