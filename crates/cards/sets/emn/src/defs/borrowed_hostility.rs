use crate::ids::BORROWED_HOSTILITY;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Borrowed Hostility: Escalate {3} (Pay this cost for each mode chosen beyond the first.)
// Choose one or both —
// • Target creature gets +3/+0 until end of turn.
// • Target creature gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BORROWED_HOSTILITY, "Borrowed Hostility", "{R}")
        .modal_choose(
            2,
            false,
            vec![
                (vec![TargetSpec::creature()], Effect::pump(0, 3, 0)),
                (
                    vec![TargetSpec::creature()],
                    Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
                ),
            ],
        )
        .choosing_at_least(1)
        .escalate("{3}")
}
