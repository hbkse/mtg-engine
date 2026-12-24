use crate::ids::BRAD_BOIMLER_EAGER_ENSIGN;
use mtg_engine_core::ability::{
    Ability, Instead, Keyword::*, ProposedEvent, StaticAbility, Trigger, Who,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Brad Boimler, Eager Ensign: Lifelink
// Whenever Brad Boimler becomes tapped, until end of turn, if one or more counters would be put on a permanent you control, that many plus one of each of those kinds of counters are put on that permanent instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRAD_BOIMLER_EAGER_ENSIGN,
        "Brad Boimler, Eager Ensign",
        "{1}{W}",
        &["Human", "Officer"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached_self()),
            vec![],
            // Rule 614.1a: a replacement effect for the rest of the turn,
            // applied to each kind of counter put on the permanent.
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Replace {
                event: ProposedEvent::counters_put(
                    ObjectFilter::permanent().you_control(),
                    None,
                    Who::any(),
                ),
                instead: Instead::plus(1),
            })]),
        )
        .with_text("Whenever Brad Boimler becomes tapped, until end of turn, if one or more counters would be put on a permanent you control, that many plus one of each of those kinds of counters are put on that permanent instead."),
    )
}
