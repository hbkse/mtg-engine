use crate::helpers::*;
use crate::ids::BLAZING_BLADE_ASKARI;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::ContinuousEffectKind;

// Blazing Blade Askari: Flanking (Whenever a creature without flanking blocks this creature, the blocking creature gets -1/-1 until end of turn.)
// {2}: This creature becomes colorless until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLAZING_BLADE_ASKARI,
        "Blazing Blade Askari",
        "{2}{R}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_ability(Ability::flanking())
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(cost("{2}"))],
            vec![],
            Effect::until_end_of_turn(
                Objects::This,
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_colors: Some(vec![]),
                    ..Default::default()
                }),
            ),
        )
        .with_text("{2}: This creature becomes colorless until end of turn."),
    )
}
