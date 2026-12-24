use crate::ids::LAIRWATCH_GIANT;
use mtg_engine_core::ability::{Ability, Keyword::*, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Lairwatch Giant: This creature can block an additional creature each combat. Whenever this creature blocks two or more creatures, it gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LAIRWATCH_GIANT,
        "Lairwatch Giant",
        "{5}{W}",
        &["Giant", "Warrior"],
        5,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::block_additional(1),
    }))
    .with_ability(
        // Rule 509.3e.
        Ability::triggered(
            Trigger::BlocksAtLeast {
                what: ObjectFilter::attached_self(),
                n: 2,
            },
            vec![],
            Effect::gain_keyword(Objects::This, FirstStrike),
        )
        .with_text("Whenever this creature blocks two or more creatures, it gains first strike until end of turn."),
    )
}
