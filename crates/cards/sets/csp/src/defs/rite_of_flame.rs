use crate::helpers::*;
use crate::ids::RITE_OF_FLAME;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Rite of Flame: Add {R}{R}, then add {R} for each card named Rite of Flame in each graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RITE_OF_FLAME, "Rite of Flame", "{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Red, ManaType::Red])),
            // Counted as it resolves (this spell is still on the stack).
            Effect::produce(ManaProduce::ChoiceCounted {
                options: vec![ManaType::Red],
                count: count(ObjectFilter::card_in_graveyard().named("Rite of Flame")),
            }),
        ]),
    )
}
