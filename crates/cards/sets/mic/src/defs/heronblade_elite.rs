use crate::helpers::*;
use crate::ids::HERONBLADE_ELITE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Heronblade Elite: Vigilance
// Whenever another Human you control enters, put a +1/+1 counter on this creature.
// {T}: Add X mana of any one color, where X is this creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HERONBLADE_ELITE,
        "Heronblade Elite",
        "{2}{G}",
        &["Human", "Warrior"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .subtype("Human")
                    .you_control()
                    .other(),
            ),
            vec![],
            plus_one_counter_on(Objects::This),
        )
        .with_text(
            "Whenever another Human you control enters, put a +1/+1 counter on this creature.",
        ),
    )
    .with_ability(tap_mana_ability(Effect::produce(
        ManaProduce::ChoiceCounted {
            options: all_colors(),
            count: Amount::Quantity {
                of: Objects::This,
                what: Quantity::Power,
            },
        },
    )))
}
