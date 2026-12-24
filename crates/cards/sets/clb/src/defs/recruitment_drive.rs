use crate::helpers::*;
use crate::ids::RECRUITMENT_DRIVE;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Recruitment Drive: Roll a d20.
// 1—9 | Create two 1/1 white Soldier creature tokens.
// 10—19 | Create two 2/2 white Knight creature tokens.
// 20 | Create three 2/2 white Knight creature tokens.
pub fn card() -> CardDefinition {
    let knights = |n| Effect::create_tokens(token("clb", token_ids::KNIGHT_2_2_WHITE), n);
    // Rules 706.1 / 706.3a.
    CardDefinition::sorcery(RECRUITMENT_DRIVE, "Recruitment Drive", "{2}{W}").spell(
        vec![],
        Effect::roll_die(
            20,
            vec![
                (
                    1,
                    9,
                    Effect::create_tokens(token("clb", token_ids::SOLDIER_1_1_WHITE), 2),
                ),
                (10, 19, knights(2)),
                (20, 20, knights(3)),
            ],
        ),
    )
}
