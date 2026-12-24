use crate::ids::SUDDEN_SPOILING;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;

// Sudden Spoiling: Split second (As long as this spell is on the stack, players can't cast spells or activate abilities that aren't mana abilities.)
// Until end of turn, creatures target player controls lose all abilities and have base power and toughness 0/2.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SUDDEN_SPOILING, "Sudden Spoiling", "{1}{B}{B}")
        .with_keywords(&[Keyword::SplitSecond])
        .spell(
            vec![TargetSpec::player()],
            // Rule 611.2c: only the creatures the player controls as it resolves.
            Effect::until_end_of_turn(
                Objects::Matching(ObjectFilter::creature().controlled_by_target(0)),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    lose_all_abilities: true,
                    set_base_pt: Some((0, 2)),
                    ..Default::default()
                }),
            ),
        )
}
