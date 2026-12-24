use crate::helpers::*;
use crate::ids::LITTJARA_MIRRORLAKE;
use mtg_engine_core::ability::{Ability, CopyCountersIf, CopyExceptions, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::ManaType::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Littjara Mirrorlake: This land enters tapped.
// {T}: Add {U}.
// {2}{G}{G}{U}, {T}, Sacrifice this land: Create a token that's a copy of target creature you control, except it enters with an additional +1/+1 counter on it. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::land(LITTJARA_MIRRORLAKE, "Littjara Mirrorlake")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(Blue))
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{2}{G}{G}{U}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::object(ObjectFilter::creature().you_control())],
                // Rule 707.9e: the counter is an additional effect of the
                // copy effect; the token enters with it (122.6a).
                Effect::CreateTokenCopies {
                    attached_to: None,
                    tapped: false,
                    of: Objects::Target(0),
                    count: Amount::Fixed(1),
                    extra: vec![],
                    extra_subtypes: vec![],
                    player: None,
                    except: CopyExceptions {
                        counters_if: vec![(CopyCountersIf::Always, CounterKind::PlusOnePlusOne, 1)],
                        ..Default::default()
                    },
},
            )
            .with_text("{2}{G}{G}{U}, {T}, Sacrifice this land: Create a token that's a copy of target creature you control, except it enters with an additional +1/+1 counter on it. Activate only as a sorcery."),
        )
}
