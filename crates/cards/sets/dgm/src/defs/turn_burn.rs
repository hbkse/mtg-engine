use crate::helpers::*;
use crate::ids::TURN_BURN;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Turn // Burn
// Turn ({2}{U}, Instant): Until end of turn, target creature loses all abilities and becomes a red Weird with base power and toughness 0/1.
// Burn ({1}{R}, Instant): Burn deals 2 damage to any target.
// Fuse (You may cast one or both halves of this card from your hand.)
pub fn card() -> CardDefinition {
    let id = TURN_BURN;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Turn", "{2}{U}").spell(
            vec![TargetSpec::creature()],
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    lose_all_abilities: true,
                    set_colors: Some(vec![Color::Red]),
                    set_subtypes: Some(strings(&["Weird"])),
                    set_base_pt: Some((0, 1)),
                    ..Default::default()
                }),
            ),
        ),
        CardDefinition::instant(id, "Burn", "{1}{R}")
            .spell(vec![TargetSpec::any_target()], Effect::damage(2, 0))
            .with_keywords(&[Keyword::Fuse]),
    )
}
