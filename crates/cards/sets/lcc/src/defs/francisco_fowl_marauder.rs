use crate::ids::FRANCISCO_FOWL_MARAUDER;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Francisco, Fowl Marauder: Flying
// Francisco can't block.
// Whenever one or more Pirates you control deal damage to a player, Francisco explores.
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FRANCISCO_FOWL_MARAUDER,
        "Francisco, Fowl Marauder",
        "{1}{B}",
        &["Bird", "Pirate"],
        0,
        1,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
    .with_ability(
        Ability::triggered(
            // Rule 603.2c: once for each player dealt damage, combat or not.
            Trigger::OneOrMore(
                EventFilter::player_dealt_damage(Who::Any, None)
                    .source(ObjectFilter::permanent().subtype("Pirate").you_control()),
            ),
            vec![],
            Effect::Explore {
                what: Objects::This,
            },
        )
        .with_text(
            "Whenever one or more Pirates you control deal damage to a player, Francisco explores.",
        ),
    )
    // Rule 702.124a: it changes only how a Commander deck is built.
    .with_keywords(&[Keyword::Partner])
}
