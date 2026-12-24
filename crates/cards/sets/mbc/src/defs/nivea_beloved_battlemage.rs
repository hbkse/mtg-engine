use crate::helpers::*;
use crate::ids::{AKROMA_ANGEL_OF_WRATH, NIVEA_BELOVED_BATTLEMAGE};
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};

// Nivea, Beloved Battlemage: Whenever a creature you control becomes blocked, you may untap it and remove it from combat.
// {5}{W}{W}{W}, Sacrifice Nivea: Create an Akroma, Angel of Wrath token. (She's a {5}{W}{W}{W} legendary 6/6 Angel creature with flying, first strike, vigilance, trample, haste, and protection from black and from red.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIVEA_BELOVED_BATTLEMAGE,
        "Nivea, Beloved Battlemage",
        "{2}{W}",
        &["Human", "Wizard", "Warrior"],
        3,
        1,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::BecomesBlocked {
                what: creatures_you_control(),
                each_creature: false,
                by: None,
            },
            vec![],
            may_untap_and_leave_combat(Objects::Triggering),
        )
        .with_text("Whenever a creature you control becomes blocked, you may untap it and remove it from combat."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{5}{W}{W}{W}"), Cost::SacrificeThis],
            vec![],
            Effect::CreateNamedToken {
                player: PlayerRef::Controller,
                card: AKROMA_ANGEL_OF_WRATH,
                count: Amount::Fixed(1),
            },
        )
        .with_text("{5}{W}{W}{W}, Sacrifice Nivea: Create an Akroma, Angel of Wrath token."),
    )
}
