use crate::helpers::*;
use crate::ids::ATALYA_SAMITE_MASTER;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, SpellMode};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Atalya, Samite Master: {X}, {T}: Choose one —
// • Prevent the next X damage that would be dealt to target creature this turn. Spend only white mana on X.
// • You gain X life. Spend only white mana on X.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ATALYA_SAMITE_MASTER,
        "Atalya, Samite Master",
        "{3}{W}{W}",
        &["Human", "Cleric"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        Ability::Activated(ActivatedAbility {
            modes: vec![
                SpellMode::new(
                    vec![TargetSpec::creature()],
                    Effect::prevent_next_damage_to_target(0, Amount::X),
                ),
                SpellMode::new(
                    vec![],
                    Effect::GainLife {
                        player: PlayerRef::Controller,
                        amount: Amount::X,
                    },
                ),
            ],
            // Rules 107.3 / 601.2h: whichever mode is chosen.
            x_color: Some(Color::White.into()),
            ..ActivatedAbility::new(vec![mana("{X}"), Cost::Tap], vec![], Effect::seq(vec![]))
        })
        .with_text("{X}, {T}: Choose one —"),
    )
}
