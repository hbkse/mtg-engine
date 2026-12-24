use crate::helpers::*;
use crate::ids::BARAD_DUR;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Barad-dûr: Barad-dûr enters tapped unless you control a legendary creature.
// {T}: Add {B}.
// {X}{X}{B}, {T}: Amass Orcs X. Activate only if a creature died this turn.
pub fn card() -> CardDefinition {
    CardDefinition::land(BARAD_DUR, "Barad-dûr")
        .legendary()
        .with_ability(enters_tapped_unless(you_control_one(
            ObjectFilter::creature()
                .supertype(Supertype::Legendary)
                .you_control(),
        )))
        .with_ability(Ability::tap_for_mana(ManaType::Black))
        .with_ability(
            Ability::Activated(ActivatedAbility {
                condition: Some(Condition::creature_died_this_turn()),
                ..ActivatedAbility::new(
                    vec![mana("{X}{X}{B}"), Cost::Tap],
                    vec![],
                    Effect::amass(PlayerRef::Controller, "Orc", Amount::X),
                )
            })
            .with_text("{X}{X}{B}, {T}: Amass Orcs X. Activate only if a creature died this turn."),
        )
}
