use crate::ids::BOMBADILS_SONG;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Bombadil's Song: Target creature you control gets +1/+1 and gains hexproof until end of turn. The Ring tempts you. (A creature with hexproof can't be the target of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(BOMBADILS_SONG, "Bombadil's Song", "{1}{G}").spell(
        vec![TargetSpec::creature().you_control()],
        Effect::seq(vec![
            Effect::pump(0, 1, 1),
            Effect::gain_keyword(Objects::Target(0), Keyword::Hexproof),
            Effect::ring_tempts_you(),
        ]),
    )
}
