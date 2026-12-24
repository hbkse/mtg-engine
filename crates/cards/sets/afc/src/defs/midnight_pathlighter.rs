use crate::helpers::*;
use crate::ids::MIDNIGHT_PATHLIGHTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::*;

// Midnight Pathlighter: Creatures you control can't be blocked except by legendary creatures.
// Whenever one or more creatures you control deal combat damage to a player, venture into the dungeon. (Enter the first room or advance to the next room.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MIDNIGHT_PATHLIGHTER,
        "Midnight Pathlighter",
        "{2}{W}{U}",
        &["Human", "Wizard"],
        2,
        3,
    )
    // Rule 509.1b.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: creatures_you_control(),
        restriction: Restriction::CantBeBlockedBy(
            ObjectFilter::creature().not_supertype(Supertype::Legendary),
        ),
    }))
    // Rules 603.2c / 701.49.
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::player_dealt_damage(Who::Any, Some(true))
                    .source(creatures_you_control()),
            ),
            vec![],
            Effect::venture(),
        )
        .with_text("Whenever one or more creatures you control deal combat damage to a player, venture into the dungeon."),
    )
}
