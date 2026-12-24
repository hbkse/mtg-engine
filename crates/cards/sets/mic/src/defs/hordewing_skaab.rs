use crate::helpers::*;
use crate::ids::HORDEWING_SKAAB;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Hordewing Skaab: Flying
// Other Zombies you control have flying.
// Whenever one or more Zombies you control deal combat damage to one or more of your opponents, you may draw cards equal to the number of opponents dealt damage this way. If you do, discard that many cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HORDEWING_SKAAB,
        "Hordewing Skaab",
        "{4}{U}",
        &["Zombie", "Horror"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::grant(
        ObjectFilter::permanent()
            .subtype("Zombie")
            .you_control()
            .other(),
        Keyword::Flying,
    ))
    // With two players, one opponent is dealt damage (rule 102.2).
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::player_dealt_damage(Who::Opponent, Some(true))
                    .source(ObjectFilter::permanent().subtype("Zombie").you_control()),
            ),
            vec![],
            may_draw_then_discard(),
        )
        .with_text("Whenever one or more Zombies you control deal combat damage to one or more of your opponents, you may draw cards equal to the number of opponents dealt damage this way. If you do, discard that many cards."),
    )
}
