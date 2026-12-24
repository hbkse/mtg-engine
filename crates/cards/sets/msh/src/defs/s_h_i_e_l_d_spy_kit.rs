use crate::ids::S_H_I_E_L_D_SPY_KIT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// S.H.I.E.L.D. Spy Kit: Equipped creature gets +1/+1.
// Whenever equipped creature attacks alone, untap it and scry 1. (Look at the top card of your library. You may put that card on the bottom.)
// Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(S_H_I_E_L_D_SPY_KIT, "S.H.I.E.L.D. Spy Kit", "{W}", "{1}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(
            Ability::triggered(
                Trigger::attacks_alone(ObjectFilter::attached()),
                vec![],
                Effect::seq(vec![Effect::Untap(Objects::Triggering), Effect::scry(1)]),
            )
            .with_text("Whenever equipped creature attacks alone, untap it and scry 1."),
        )
}
