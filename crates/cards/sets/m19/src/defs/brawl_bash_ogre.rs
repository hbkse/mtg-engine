use crate::ids::BRAWL_BASH_OGRE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Brawl-Bash Ogre: Menace (This creature can't be blocked except by two or more creatures.)
// Whenever this creature attacks, you may sacrifice another creature. If you do, this creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRAWL_BASH_OGRE,
        "Brawl-Bash Ogre",
        "{2}{B}{R}",
        &["Ogre", "Warrior"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::when_attacks(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Sacrifice {
                filter: ObjectFilter::creature().you_control().other(),
            },
            then: Some(Box::new(Effect::pump_self(2, 2))),
            otherwise: None,
        })
        .with_text("Whenever this creature attacks, you may sacrifice another creature. If you do, this creature gets +2/+2 until end of turn."),
    )
}
