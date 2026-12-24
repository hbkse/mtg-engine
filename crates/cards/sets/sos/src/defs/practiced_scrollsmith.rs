use crate::ids::PRACTICED_SCROLLSMITH;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects, PlayTerms, PlayUntil};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Practiced Scrollsmith: First strike
// When this creature enters, exile target noncreature, nonland card from your graveyard. Until the end of your next turn, you may cast that card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PRACTICED_SCROLLSMITH, "Practiced Scrollsmith", "{R}{R/W}{W}", &["Dwarf", "Cleric"], 3, 2)
        .with_keywords(&[FirstStrike])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard().not_type(Creature).not_type(Land).you_control(),
                )],
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)).named("exiled"),
                    Effect::MayPlay {
                        what: Objects::named("exiled"),
                        choose: None,
                        until: PlayUntil::EndOfYourNextTurn,
                        free: false,
                        cast_only: true,
                        terms: PlayTerms::default(),
                    },
                ]),
            )
            .with_text("When this creature enters, exile target noncreature, nonland card from your graveyard. Until the end of your next turn, you may cast that card."),
        )
}
