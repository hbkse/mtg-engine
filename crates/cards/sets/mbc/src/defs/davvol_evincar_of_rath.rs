use crate::helpers::*;
use crate::ids::DAVVOL_EVINCAR_OF_RATH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, PlayerRef};
use mtg_engine_core::mana::ManaType;

// Davvol, Evincar of Rath: Whenever another creature you control enters, you lose 1 life and add {B}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAVVOL_EVINCAR_OF_RATH,
        "Davvol, Evincar of Rath",
        "{2}{B}{G}",
        &["Phyrexian", "Noble"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control().other()),
            vec![],
            Effect::seq(vec![
                lose(1, PlayerRef::Controller),
                Effect::produce(ManaProduce::Fixed(vec![ManaType::Black])),
            ]),
        )
        .with_text("Whenever another creature you control enters, you lose 1 life and add {B}."),
    )
}
