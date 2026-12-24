use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

/// Icingdeath, Frost Tongue: a legendary white Equipment artifact token with
/// "Equipped creature gets +2/+0", "Whenever equipped creature attacks, tap
/// target creature defending player controls" and equip {2}.
pub fn token() -> CardDefinition {
    CardDefinition::artifact_token("Icingdeath, Frost Tongue", &["Equipment"])
        .with_color_indicator(&[Color::White])
        .legendary()
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
        .with_ability(
            Ability::triggered(
                Trigger::attacks(ObjectFilter::attached()),
                vec![TargetSpec::object(ObjectFilter::creature().opponent_controls())],
                Effect::Tap(Objects::Target(0)),
            )
            .with_text("Whenever equipped creature attacks, tap target creature defending player controls."),
        )
        .with_ability(Ability::equip("{2}"))
}
