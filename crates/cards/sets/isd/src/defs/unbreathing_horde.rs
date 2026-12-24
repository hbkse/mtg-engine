use crate::helpers::*;
use crate::ids::UNBREATHING_HORDE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

use mtg_engine_core::object::CounterKind;

// Unbreathing Horde: This creature enters with a +1/+1 counter on it for each other Zombie you control and each Zombie card in your graveyard.
// If this creature would be dealt damage, prevent that damage and remove a +1/+1 counter from it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNBREATHING_HORDE,
        "Unbreathing Horde",
        "{2}{B}",
        &["Zombie"],
        0,
        0,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: count(ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                ObjectFilter::permanent().you_control().subtype("Zombie").other(),
                ObjectFilter::card_in_graveyard().you_own().subtype("Zombie"),
            ])),
        condition: None,
    }))
    // Rules 615.1a / 615.5.
    .with_ability(Ability::Static(StaticAbility::Prevent {
        combat: None,
        to: Some(ObjectFilter::attached_self()),
        to_player: None,
        from: None,
        amount: PreventionAmount::All,
        then: Some(Box::new(Effect::RemoveCounters {
            from: Objects::This,
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
        })),
    }))
}
