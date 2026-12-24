use crate::ids::MALAKIR_REBIRTH_MALAKIR_MIRE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::TargetSpec;

// Malakir Rebirth: Choose target creature. You lose 2 life. Until end of turn, that creature gains "When this creature dies, return it to the battlefield tapped under its owner's control."
// // Malakir Mire: This land enters tapped.
// {T}: Add {B}.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MALAKIR_REBIRTH_MALAKIR_MIRE, "Malakir Rebirth", "{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::LoseLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(2),
            },
            Effect::gain_ability(
                Objects::Target(0),
                Ability::when_dies(Effect::PutOntoBattlefield {
                    what: Objects::This,
                    owner_controls: true,
                    tapped: true,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                })
                .with_text("When this creature dies, return it to the battlefield tapped under its owner's control."),
            ),
        ]),
    )
    .with_modal_back_face(
            CardDefinition::land(MALAKIR_REBIRTH_MALAKIR_MIRE, "Malakir Mire")
                .with_ability(Ability::enters_tapped())
                .with_ability(Ability::tap_for_mana(ManaType::Black)),
        )
}
