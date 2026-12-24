use crate::helpers::*;
use crate::ids::NOW_FOR_WRATH_NOW_FOR_RUIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Now for Wrath, Now for Ruin!: Put a +1/+1 counter on each creature you control. They gain vigilance until end of turn. The Ring tempts you.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        NOW_FOR_WRATH_NOW_FOR_RUIN,
        "Now for Wrath, Now for Ruin!",
        "{3}{W}",
    )
    .spell(
        vec![],
        Effect::seq(vec![
            // "They" are the creatures you control now.
            Effect::call("they", Objects::Matching(creatures_you_control())),
            plus_one_counter(Objects::named("they")),
            Effect::gain_keyword(Objects::named("they"), Keyword::Vigilance),
            Effect::ring_tempts_you(),
        ]),
    )
}
