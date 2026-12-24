use crate::ids::THE_SERPENT_SOCIETY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// The Serpent Society: Deathtouch
// Ward—Get five poison counters. (A player with ten or more poison counters loses the game.)
// Whenever another creature you control with deathtouch dies, each opponent sacrifices a nontoken creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_SERPENT_SOCIETY,
        "The Serpent Society",
        "{1}{B}{G}",
        &["Human", "Snake", "Villain"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(Ability::ward_with(
        ResolutionCost::Poison { count: 5 },
        "Get five poison counters.",
    ))
    .with_ability(
        Ability::triggered(
            Trigger::dies(
                ObjectFilter::creature()
                    .you_control()
                    .with_keyword(Keyword::Deathtouch)
                    .other(),
            ),
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::EachOpponent,
                filter: ObjectFilter::creature().you_control().token(false),
                count: Amount::Fixed(1),
            },
        )
        .with_text("Whenever another creature you control with deathtouch dies, each opponent sacrifices a nontoken creature of their choice."),
    )
}
