use crate::ids::BOUNTY_OF_MIGHT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Bounty of Might: Target creature gets +3/+3 until end of turn.
// Target creature gets +3/+3 until end of turn.
// Target creature gets +3/+3 until end of turn.
pub fn card() -> CardDefinition {
    // Rule 115.3: the same creature may be chosen once for each instance of
    // "target creature".
    CardDefinition::instant(BOUNTY_OF_MIGHT, "Bounty of Might", "{4}{G}{G}").spell(
        vec![
            TargetSpec::creature().separate_word(),
            TargetSpec::creature().separate_word(),
            TargetSpec::creature().separate_word(),
        ],
        Effect::seq(vec![
            Effect::pump(0, 3, 3),
            Effect::pump(1, 3, 3),
            Effect::pump(2, 3, 3),
        ]),
    )
}
