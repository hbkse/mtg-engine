use crate::helpers::*;
use crate::ids::EIDOLON_OF_ASTRAL_WINDS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Eidolon of Astral Winds: Vigilance
// Constellation — Whenever this creature or another enchantment you control enters, choose target creature you control. Until end of turn, that creature has base power and toughness 4/4 and gains flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EIDOLON_OF_ASTRAL_WINDS,
        "Eidolon of Astral Winds",
        "{2}{W}",
        &["Spirit"],
        2,
        4,
    )
    .also_type(CardType::Enchantment)
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            constellation_with_this(),
            vec![TargetSpec::object(creatures_you_control())],
            Effect::seq(vec![
                Effect::until_end_of_turn(
                    Objects::Target(0),
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        set_base_pt: Some((4, 4)),
                        ..Default::default()
                    }),
                ),
                Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
            ]),
        )
        .with_text("Constellation — Whenever this creature or another enchantment you control enters, choose target creature you control. Until end of turn, that creature has base power and toughness 4/4 and gains flying."),
    )
}
