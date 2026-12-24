use crate::helpers::*;
use crate::ids::REYAV_MASTER_SMITH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Reyav, Master Smith: Whenever a creature you control that's enchanted or equipped attacks, that creature gains double strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(REYAV_MASTER_SMITH, "Reyav, Master Smith", "{R}{W}", &["Dwarf", "Artificer"], 2, 2)
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::attacks(creatures_you_control().any_of(vec![
                ObjectFilter::creature().enchanted(true),
                ObjectFilter::creature().equipped(true),
            ])),
            vec![],
            Effect::gain_keyword(Objects::Triggering, Keyword::DoubleStrike),
        )
        .with_text("Whenever a creature you control that's enchanted or equipped attacks, that creature gains double strike until end of turn."),
    )
}
