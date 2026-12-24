use crate::ids::NETCASTER_SPIDER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Netcaster Spider: Reach (This creature can block creatures with flying.)
// Whenever this creature blocks a creature with flying, this creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NETCASTER_SPIDER,
        "Netcaster Spider",
        "{2}{G}",
        &["Spider"],
        2,
        3,
    )
    .with_keywords(&[Reach])
    .with_ability(
        Ability::triggered(
            Trigger::Blocks {
                what: ObjectFilter::attached_self(),
                each_creature: true,
                blocked: Some(ObjectFilter::creature().with_keyword(Flying)),
            },
            vec![],
            Effect::pump_self(2, 0),
        )
        .with_text("Whenever this creature blocks a creature with flying, this creature gets +2/+0 until end of turn."),
    )
}
