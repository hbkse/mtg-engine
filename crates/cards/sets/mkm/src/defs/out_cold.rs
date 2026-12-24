use crate::helpers::tap_and_stun;
use crate::ids::OUT_COLD;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Out Cold: This spell can't be countered. (This includes by the ward ability.)
// Tap up to two target creatures and put a stun counter on each of them. Investigate. (If a permanent with a stun counter would become untapped, remove one from it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(OUT_COLD, "Out Cold", "{3}{U}")
        .with_ability(Ability::Static(StaticAbility::cant_be_countered(
            ObjectFilter::spell().this(),
        )))
        .spell(
            vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
            Effect::seq(vec![
                tap_and_stun(Objects::EachTarget),
                Effect::investigate(),
            ]),
        )
}
