use crate::helpers::*;
use crate::ids::SILK_WEB_WEAVER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Silk, Web Weaver: Web-slinging {1}{G}{W} (You may cast this spell for {1}{G}{W} if you also return a tapped creature you control to its owner's hand.)
// Whenever you cast a creature spell, create a 1/1 green and white Human Citizen creature token.
// {3}{G}{W}: Creatures you control get +2/+2 and gain vigilance until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SILK_WEB_WEAVER,
        "Silk, Web Weaver",
        "{2}{G}{W}",
        &["Spider", "Human", "Hero"],
        3,
        5,
    )
    .legendary()
    .with_ability(Ability::web_slinging("{1}{G}{W}"))
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().with_type(CardType::Creature)),
            vec![],
            Effect::create_tokens(token("spm", token_ids::HUMAN_CITIZEN), 1),
        )
        .with_text("Whenever you cast a creature spell, create a 1/1 green and white Human Citizen creature token."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{G}{W}")],
            vec![],
            Effect::seq(vec![
                pump_team(2, 2),
                Effect::gain_keyword(
                    Objects::Matching(creatures_you_control()),
                    Keyword::Vigilance,
                ),
            ]),
        )
        .with_text("{3}{G}{W}: Creatures you control get +2/+2 and gain vigilance until end of turn."),
    )
}
