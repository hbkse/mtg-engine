use crate::ids::WARCHANTER_OF_MOGIS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Warchanter of Mogis: Inspired — Whenever this creature becomes untapped, target creature you control gains intimidate until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WARCHANTER_OF_MOGIS,
        "Warchanter of Mogis",
        "{3}{B}{B}",
        &["Minotaur", "Shaman"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::becomes_untapped(ObjectFilter::attached_self()),
            vec![TargetSpec::creature().you_control()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Intimidate),
        )
        .with_text("Inspired — Whenever this creature becomes untapped, target creature you control gains intimidate until end of turn."),
    )
}
