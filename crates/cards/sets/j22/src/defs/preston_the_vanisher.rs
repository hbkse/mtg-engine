use crate::helpers::*;
use crate::ids::PRESTON_THE_VANISHER;
use mtg_engine_core::ability::{Ability, CopyExceptions, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Preston, the Vanisher: Whenever another nontoken creature you control enters, if it wasn't cast, create a token that's a copy of that creature, except it's a 0/1 white Illusion.
// {1}{W}, Sacrifice five Illusions: Exile target nonland permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PRESTON_THE_VANISHER, "Preston, the Vanisher", "{3}{W}", &["Rabbit", "Wizard"], 2, 5)
        .legendary()
        .with_ability(Ability::triggered(
            Trigger::enters(creatures_you_control().other().token(false).not_cast()),
            vec![],
            token_copy(
                Objects::Triggering,
                CopyExceptions {
                    power_toughness: Some((0, 1)),
                    set_colors: Some(vec![Color::White]),
                    set_subtypes: Some(strings(&["Illusion"])),
                    ..Default::default()
                },
            ),
        ).with_text("Whenever another nontoken creature you control enters, if it wasn't cast, create a token that's a copy of that creature, except it's a 0/1 white Illusion."))
        .with_ability(Ability::activated(
            vec![
                mana("{1}{W}"),
                Cost::sacrifice_permanents(ObjectFilter::permanent().subtype("Illusion").you_control(), 5, vec![]),
            ],
            vec![TargetSpec::object(nonland_permanent())],
            Effect::exile(Objects::Target(0)),
        ).with_text("{1}{W}, Sacrifice five Illusions: Exile target nonland permanent."))
}
