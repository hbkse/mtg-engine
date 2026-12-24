use crate::helpers::*;
use crate::ids::SWOOPING_TALON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::*;

// Swooping Talon: Flying
// {1}: This creature loses flying until end of turn.
// Provoke (Whenever this creature attacks, you may have target creature defending player controls untap and block it if able.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SWOOPING_TALON,
        "Swooping Talon",
        "{4}{W}{W}",
        &["Bird", "Soldier"],
        2,
        6,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{1}")],
            vec![],
            Effect::until_end_of_turn(
                Objects::This,
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    lose_keywords: vec![Keyword::Flying],
                    ..Default::default()
                }),
            ),
        )
        .with_text("{1}: This creature loses flying until end of turn."),
    )
    .with_ability(Ability::provoke())
}
