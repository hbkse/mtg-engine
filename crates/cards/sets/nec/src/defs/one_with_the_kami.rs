use crate::helpers::*;
use crate::ids::ONE_WITH_THE_KAMI;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// One with the Kami: Flash
// Enchant creature you control
// Whenever enchanted creature or another modified creature you control dies, create X 1/1 colorless Spirit creature tokens, where X is that creature's power. (Equipment, Auras you control, and counters are modifications.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(ONE_WITH_THE_KAMI,
        "One with the Kami", "{3}{G}", creatures_you_control())
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(
            // Rule 603.10a: enchanted or modified (700.9) as it last existed.
            Trigger::dies(ObjectFilter::creature().any_of(vec![
                ObjectFilter::attached(),
                creatures_you_control().modified(true),
            ])),
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("nec", token_ids::SPIRIT_1_1_COLORLESS),
                Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::Power,
                },
            ),
        )
        .with_text("Whenever enchanted creature or another modified creature you control dies, create X 1/1 colorless Spirit creature tokens, where X is that creature's power."),
    )
}
