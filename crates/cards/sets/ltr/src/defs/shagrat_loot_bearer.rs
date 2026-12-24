use crate::ids::SHAGRAT_LOOT_BEARER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shagrat, Loot Bearer: Whenever Shagrat attacks, attach up to one target Equipment to it. Then amass Orcs X, where X is the number of Equipment attached to Shagrat. (Control of the Equipment doesn't change. To amass Orcs X, put X +1/+1 counters on an Army you control. It's also an Orc. If you don't control an Army, create a 0/0 black Orc Army creature token first.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHAGRAT_LOOT_BEARER,
        "Shagrat, Loot Bearer",
        "{2}{B}{R}",
        &["Orc", "Soldier"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(ObjectFilter::permanent().subtype("Equipment")).optional()],
            Effect::seq(vec![
                Effect::Attach {
                    what: Objects::Target(0),
                    to: Objects::This,
                },
                Effect::amass(
                    PlayerRef::Controller,
                    "Orc",
                    // Rule 608.2h: those that were attached to it if it has
                    // left the battlefield.
                    Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::AttachedWhenItLeft(
                            ObjectFilter::permanent().subtype("Equipment"),
                        ),
                    },
                ),
            ]),
        )
        .with_text("Whenever Shagrat attacks, attach up to one target Equipment to it. Then amass Orcs X, where X is the number of Equipment attached to Shagrat. (Control of the Equipment doesn't change. To amass Orcs X, put X +1/+1 counters on an Army you control. It's also an Orc. If you don't control an Army, create a 0/0 black Orc Army creature token first.)"),
    )
}
