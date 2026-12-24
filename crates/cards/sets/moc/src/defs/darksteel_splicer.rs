use crate::helpers::*;
use crate::ids::DARKSTEEL_SPLICER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Darksteel Splicer: Whenever this creature or another nontoken Phyrexian you control enters, create X 3/3 colorless Phyrexian Golem artifact creature tokens, where X is the number of opponents you have.
// Golems you control have indestructible.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DARKSTEEL_SPLICER,
        "Darksteel Splicer",
        "{6}{W}",
        &["Phyrexian", "Artificer"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().any_of(vec![
            ObjectFilter::attached_self(),
            ObjectFilter::permanent().subtype("Phyrexian").token(false).you_control(),
        ])),
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("moc", token_ids::PHYREXIAN_GOLEM),
                Amount::CountPlayers {
                    players: PlayerRef::EachOpponent,
                    condition: Box::new(Condition::All(vec![])),
                },
            ),
        )
        .with_text("Whenever this creature or another nontoken Phyrexian you control enters, create X 3/3 colorless Phyrexian Golem artifact creature tokens, where X is the number of opponents you have."),
    )
    .with_ability(Ability::grant(
        ObjectFilter::permanent().subtype("Golem").you_control(),
        Keyword::Indestructible,
    ))
}
