use crate::ids::WARPED_RESEARCHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;

// Warped Researcher: Whenever a player cycles a card, this creature gains flying and shroud until end of turn. (It can't be the target of spells or abilities.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WARPED_RESEARCHER,
        "Warped Researcher",
        "{4}{U}",
        &["Human", "Wizard", "Mutant"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(EventFilter::new(EventKind::Cycled)),
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::This, Keyword::Flying),
                Effect::gain_keyword(Objects::This, Keyword::Shroud),
            ]),
        )
        .with_text("Whenever a player cycles a card, this creature gains flying and shroud until end of turn."),
    )
}
