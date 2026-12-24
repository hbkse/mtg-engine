use crate::helpers::*;
use crate::ids::AHN_CROP_INVADER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ahn-Crop Invader: During your turn, this creature has first strike.
// {1}, Sacrifice another creature: This creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AHN_CROP_INVADER,
        "Ahn-Crop Invader",
        "{2}{R}",
        &["Zombie", "Minotaur", "Warrior"],
        2,
        2,
    )
    .with_ability(self_static(
        Condition::YourTurn,
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::FirstStrike)),
        },
    ))
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}"),
                Cost::SacrificeMatching(creatures_you_control().other()),
            ],
            vec![],
            Effect::pump_self(2, 0),
        )
        .with_text("{1}, Sacrifice another creature: This creature gets +2/+0 until end of turn."),
    )
}
