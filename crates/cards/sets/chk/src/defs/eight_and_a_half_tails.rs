use crate::helpers::*;
use crate::ids::EIGHT_AND_A_HALF_TAILS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetFilter;
use mtg_engine_core::target::TargetSpec;

// Eight-and-a-Half-Tails: {1}{W}: Target permanent you control gains protection from white until end of turn.
// {1}: Target spell or permanent becomes white until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EIGHT_AND_A_HALF_TAILS,
        "Eight-and-a-Half-Tails",
        "{W}{W}",
        &["Fox", "Cleric"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}")],
            vec![TargetSpec::permanent().you_control()],
            Effect::gain_ability(
                Objects::Target(0),
                Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).color(Color::White)),
            ),
        )
        .with_text(
            "{1}{W}: Target permanent you control gains protection from white until end of turn.",
        ),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}")],
            vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
                TargetFilter::Object(ObjectFilter::spell()),
                TargetFilter::Object(ObjectFilter::permanent()),
            ]))],
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_colors: Some(vec![Color::White]),
                    ..Default::default()
                }),
            ),
        )
        .with_text("{1}: Target spell or permanent becomes white until end of turn."),
    )
}
