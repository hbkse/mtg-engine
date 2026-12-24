use crate::helpers::*;
use crate::ids::RIME_CHILL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Rime Chill: Vivid — This spell costs {1} less to cast for each color among permanents you control.
// Tap up to two target creatures. Put a stun counter on each of them. (If a permanent with a stun counter would become untapped, remove one from it instead.)
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RIME_CHILL, "Rime Chill", "{6}{U}")
        .with_ability(Ability::CostsLessBy(vivid()))
        .spell(
            vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
            Effect::seq(vec![tap_and_stun(Objects::EachTarget), Effect::draw(1)]),
        )
}
