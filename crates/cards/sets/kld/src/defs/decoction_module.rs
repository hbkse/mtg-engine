use crate::helpers::*;
use crate::ids::DECOCTION_MODULE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Decoction Module: Whenever a creature you control enters, you get {E} (an energy counter).
// {4}, {T}: Return target creature you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DECOCTION_MODULE, "Decoction Module", "{2}")
        .with_ability(
            Ability::triggered(
                Trigger::enters(ObjectFilter::creature().you_control()),
                vec![],
                Effect::energy(PlayerRef::Controller, 1),
            )
            .with_text("Whenever a creature you control enters, you get {E} (an energy counter)."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{4}"), Cost::Tap],
                vec![TargetSpec::object(ObjectFilter::creature().you_control())],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("{4}, {T}: Return target creature you control to its owner's hand."),
        )
}
