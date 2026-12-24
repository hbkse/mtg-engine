use crate::helpers::*;
use crate::ids::FORTIFIED_BEACHHEAD;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Fortified Beachhead: As this land enters, you may reveal a Soldier card from your hand. This land enters tapped unless you revealed a Soldier card this way or you control a Soldier.
// {T}: Add {W} or {U}.
// {5}, {T}: Soldiers you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::land(FORTIFIED_BEACHHEAD, "Fortified Beachhead")
        .with_ability(Ability::Static(StaticAbility::BeholdOrEntersTapped {
            filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Soldier"),
        }))
        .with_ability(Ability::tap_for_mana_of_choice(&[
            ManaType::White,
            ManaType::Blue,
        ]))
        .with_ability(
            Ability::activated(
                vec![mana("{5}"), Cost::Tap],
                vec![],
                Effect::Pump {
                    what: Objects::Matching(
                        ObjectFilter::permanent().you_control().subtype("Soldier"),
                    ),
                    power: mtg_engine_core::effect::Amount::Fixed(1),
                    toughness: mtg_engine_core::effect::Amount::Fixed(1),
                },
            )
            .with_text("{5}, {T}: Soldiers you control get +1/+1 until end of turn."),
        )
}
