use crate::ids::SHELTERING_WORD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sheltering Word: Target creature you control gains hexproof until end of turn. You gain life equal to that creature's toughness. (A creature with hexproof can't be the target of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SHELTERING_WORD, "Sheltering Word", "{1}{G}").spell(
        vec![TargetSpec::creature().you_control()],
        Effect::seq(vec![
            Effect::gain_keyword(Objects::Target(0), Keyword::Hexproof),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::Toughness,
                },
            },
        ]),
    )
}
