use crate::ids::THE_VISION_AND_SCARLET_WITCH;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// The Vision and Scarlet Witch: Flying
// Whenever you cast a spell, add {R} and put a +1/+1 counter on The Vision and Scarlet Witch.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_VISION_AND_SCARLET_WITCH,
        "The Vision and Scarlet Witch",
        "{2}{R}{R}",
        &["Mutant", "Hero"],
        3,
        3,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell()),
            vec![],
            Effect::seq(vec![
                Effect::add_mana(ManaType::Red),
                Effect::plus_one_counters_on_self(1),
            ]),
        )
        .with_text("Whenever you cast a spell, add {R} and put a +1/+1 counter on The Vision and Scarlet Witch."),
    )
}
