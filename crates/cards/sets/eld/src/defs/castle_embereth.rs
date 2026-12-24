use crate::helpers::*;
use crate::ids::CASTLE_EMBERETH;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::ManaType::Red;
use mtg_engine_core::target::ObjectFilter;

// Castle Embereth: This land enters tapped unless you control a Mountain.
// {T}: Add {R}.
// {1}{R}{R}, {T}: Creatures you control get +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::land(CASTLE_EMBERETH, "Castle Embereth")
        .with_ability(enters_tapped_unless(you_control_one(
            ObjectFilter::permanent().subtype("Mountain"),
        )))
        .with_ability(Ability::tap_for_mana(Red))
        .with_ability(
            Ability::activated(
                vec![mana("{1}{R}{R}"), Cost::Tap],
                vec![],
                Effect::Pump {
                    what: Objects::Matching(creatures_you_control()),
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(0),
                },
            )
            .with_text("{1}{R}{R}, {T}: Creatures you control get +1/+0 until end of turn."),
        )
}
