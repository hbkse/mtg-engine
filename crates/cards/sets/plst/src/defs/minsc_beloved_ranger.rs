use crate::helpers::*;
use crate::ids::MINSC_BELOVED_RANGER;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Minsc, Beloved Ranger: When Minsc enters, create Boo, a legendary 1/1 red Hamster creature token with trample and haste.
// {X}: Until end of turn, target creature you control has base power and toughness X/X and becomes a Giant in addition to its other types. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MINSC_BELOVED_RANGER,
        "Minsc, Beloved Ranger",
        "{R}{G}{W}",
        &["Human", "Ranger"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("afr", token_ids::BOO), 1))
            .with_text("When Minsc enters, create Boo, a legendary 1/1 red Hamster creature token with trample and haste."),
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{X}")],
            vec![TargetSpec::creature().you_control()],
            Effect::seq(vec![
                Effect::until_end_of_turn(
                    Objects::Target(0),
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_subtypes: vec!["Giant".into()],
                        ..Default::default()
                    }),
                ),
                Effect::set_base_power_toughness(Objects::Target(0), Amount::X, Amount::X, true),
            ]),
        )
        .with_text("{X}: Until end of turn, target creature you control has base power and toughness X/X and becomes a Giant in addition to its other types. Activate only as a sorcery."),
    )
}
