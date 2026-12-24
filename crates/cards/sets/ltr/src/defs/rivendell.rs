use crate::helpers::*;
use crate::ids::RIVENDELL;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Rivendell: Rivendell enters tapped unless you control a legendary creature.
// {T}: Add {U}.
// {1}{U}, {T}: Scry 2. Activate only if you control a legendary creature.
pub fn card() -> CardDefinition {
    let legendary_creature = || {
        you_control_one(
            ObjectFilter::creature()
                .supertype(Supertype::Legendary)
                .you_control(),
        )
    };
    CardDefinition::land(RIVENDELL, "Rivendell")
        .legendary()
        .with_ability(enters_tapped_unless(legendary_creature()))
        .with_ability(Ability::tap_for_mana(ManaType::Blue))
        .with_ability(
            Ability::Activated(ActivatedAbility {
                condition: Some(legendary_creature()),
                ..ActivatedAbility::new(vec![mana("{1}{U}"), Cost::Tap], vec![], Effect::scry(2))
            })
            .with_text("{1}{U}, {T}: Scry 2. Activate only if you control a legendary creature."),
        )
}
