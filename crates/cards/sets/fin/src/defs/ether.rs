use crate::helpers::*;
use crate::ids::ETHER;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType::Blue;
use mtg_engine_core::state::DelayedAt;

// Ether: {T}, Exile this artifact: Add {U}. When you next cast an instant or sorcery spell this turn, copy that spell. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ETHER, "Ether", "{3}{U}").with_ability(mana_ability(
        vec![Cost::Tap, Cost::ExileThis],
        Effect::seq(vec![
            Effect::produce(ManaProduce::Fixed(vec![Blue])),
            Effect::Delayed {
                at: DelayedAt::YouNextCast(instant_or_sorcery_spell()),
                effect: Box::new(Effect::copy_spell(Objects::Triggering)),
                targets: vec![],
                this_turn: true,
            },
        ]),
    ))
}
