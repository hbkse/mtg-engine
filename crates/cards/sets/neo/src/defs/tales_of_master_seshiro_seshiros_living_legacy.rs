use crate::helpers::*;
use crate::ids::TALES_OF_MASTER_SESHIRO_SESHIROS_LIVING_LEGACY;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Haste, Vigilance},
};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Tales of Master Seshiro: (As this Saga enters and after your draw step, add a lore counter.)
// I, II — Put a +1/+1 counter on target creature or Vehicle you control. It gains vigilance until end of turn.
// III — Exile this Saga, then return it to the battlefield transformed under your control.
// // Seshiro's Living Legacy: Vigilance, haste
pub fn card() -> CardDefinition {
    CardDefinition::saga(
        TALES_OF_MASTER_SESHIRO_SESHIROS_LIVING_LEGACY,
        "Tales of Master Seshiro",
        "{4}{G}",
    )
    .with_ability(
        Ability::chapter(
            &[1, 2],
            vec![TargetSpec::object(creature_or_vehicle().you_control())],
            Effect::seq(vec![
                plus_counter(0),
                Effect::gain_keyword(Objects::Target(0), Vigilance),
            ]),
        )
        .with_text("I, II — Put a +1/+1 counter on target creature or Vehicle you control. It gains vigilance until end of turn."),
    )
    .with_ability(
        // Rule 712.11a: it returns with its back face up.
        Ability::chapter(
            &[3],
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::This).named("exiled"),
                Effect::PutOntoBattlefieldTransformed(Objects::named("exiled")),
            ]),
        )
        .with_text("III — Exile this Saga, then return it to the battlefield transformed under your control."),
    )
    .with_back_face(
        CardDefinition::creature(
            TALES_OF_MASTER_SESHIRO_SESHIROS_LIVING_LEGACY,
            "Seshiro's Living Legacy",
            "",
            &["Snake", "Warrior"],
            5,
            5,
        )
        .also_type(CardType::Enchantment)
        .with_color_indicator(&[Color::Green])
        .with_keywords(&[Vigilance, Haste]),
    )
}
