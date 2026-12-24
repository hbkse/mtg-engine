use crate::helpers::*;
use crate::ids::MINAS_TIRITH;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Who};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{EventRole, ObjectFilter};

// Minas Tirith: Minas Tirith enters tapped unless you control a legendary creature.
// {T}: Add {W}.
// {1}{W}, {T}: Draw a card. Activate only if you attacked with two or more creatures this turn.
pub fn card() -> CardDefinition {
    CardDefinition::land(MINAS_TIRITH, "Minas Tirith")
        .legendary()
        .with_ability(enters_tapped_unless(you_control_one(
            ObjectFilter::creature()
                .supertype(Supertype::Legendary)
                .you_control(),
        )))
        .with_ability(Ability::tap_for_mana(ManaType::White))
        .with_ability(
            Ability::Activated(ActivatedAbility {
                condition: Some(Condition::attacked_with_creatures_this_turn(2)),
                ..ActivatedAbility::new(
                    vec![mana("{1}{W}"), Cost::Tap],
                    vec![],
                    Effect::draw(1),
                )
            })
            .with_text("{1}{W}, {T}: Draw a card. Activate only if you attacked with two or more creatures this turn."),
        )
}
