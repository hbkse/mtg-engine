use crate::ids::TRAITORS_CLUTCH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;

// Traitor's Clutch: Target creature gets +1/+0, becomes black, and gains shadow until end of turn. (It can block or be blocked by only creatures with shadow.)
// Flashback {1}{B} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(TRAITORS_CLUTCH, "Traitor's Clutch", "{4}{B}")
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::pump(0, 1, 0),
                Effect::until_end_of_turn(
                    Objects::Target(0),
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        set_colors: Some(vec![Color::Black]),
                        ..Default::default()
                    }),
                ),
                Effect::gain_keyword(Objects::Target(0), Keyword::Shadow),
            ]),
        )
        .with_ability(Ability::flashback("{1}{B}"))
}
