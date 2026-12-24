use crate::helpers::*;
use crate::ids::OATH_OF_GIDEON;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::object::CounterKind;

// Oath of Gideon: When Oath of Gideon enters, create two 1/1 white Kor Ally creature tokens.
// Each planeswalker you control enters with an additional loyalty counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(OATH_OF_GIDEON, "Oath of Gideon", "{2}{W}")
        .legendary()
        .with_ability(
            Ability::when_enters(Effect::create_tokens(token("ogw", token_ids::KOR_ALLY), 2))
                .with_text(
                    "When Oath of Gideon enters, create two 1/1 white Kor Ally creature tokens.",
                ),
        )
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::Enters {
                what: planeswalkers_you_control(),
            },
            instead: Instead::EntersWithCounters {
                counter: CounterKind::Loyalty,
                count: Amount::Fixed(1),
            },
        }))
}
