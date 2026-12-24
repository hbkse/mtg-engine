use crate::helpers::*;
use crate::ids::BRETAGARD_STRONGHOLD;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::ManaType::Green;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Bretagard Stronghold: This land enters tapped.
// {T}: Add {G}.
// {G}{W}{W}, {T}, Sacrifice this land: Put a +1/+1 counter on each of up to two target creatures you control. They gain vigilance and lifelink until end of turn. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::land(BRETAGARD_STRONGHOLD, "Bretagard Stronghold")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(Green))
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{G}{W}{W}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::creature().you_control().up_to(Amount::Fixed(2))],
                Effect::seq(vec![
                    put_counters(Objects::EachTarget, CounterKind::PlusOnePlusOne, 1),
                    Effect::gain_keyword(Objects::EachTarget, Vigilance),
                    Effect::gain_keyword(Objects::EachTarget, Lifelink),
                ]),
            )
            .with_text("{G}{W}{W}, {T}, Sacrifice this land: Put a +1/+1 counter on each of up to two target creatures you control. They gain vigilance and lifelink until end of turn. Activate only as a sorcery."),
        )
}
