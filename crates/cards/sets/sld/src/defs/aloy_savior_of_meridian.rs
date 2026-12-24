use crate::helpers::*;
use crate::ids::ALOY_SAVIOR_OF_MERIDIAN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::Predicate;

// Aloy, Savior of Meridian: Vigilance, reach
// In You, All Things Are Possible — Whenever one or more artifact creatures you control attack, discover X, where X is the greatest power among them. (Exile cards from the top of your library until you exile a nonland card with that mana value or less. Cast it without paying its mana cost or put it into your hand. Put the rest on the bottom in a random order.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ALOY_SAVIOR_OF_MERIDIAN, "Aloy, Savior of Meridian", "{3}{G}{U}", &["Human", "Warrior"], 3, 5)
        .legendary()
        .with_keywords(&[Keyword::Vigilance, Keyword::Reach])
        .with_ability(
            Ability::triggered(
                // Rules 508.3d / 603.2c: once for the declaration; "them"
                // is the artifact creatures declared as attackers then.
                Trigger::OneOrMore(
                    EventFilter::new(EventKind::Attacked).object(
                        creatures_you_control().with(Predicate::Type(vec![CardType::Artifact])),
                    ),
                ),
                vec![],
                // Rule 608.2h: each one's power as it resolves, or as it
                // last existed.
                Effect::discover(
                    PlayerRef::Controller,
                    Amount::Aggregate {
                        over: Objects::named("them"),
                        what: Aggregate::GreatestPower,
                    },
                ),
            )
            .with_text("In You, All Things Are Possible — Whenever one or more artifact creatures you control attack, discover X, where X is the greatest power among them."),
        )
}
