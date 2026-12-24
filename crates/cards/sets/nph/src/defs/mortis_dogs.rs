use crate::ids::MORTIS_DOGS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mortis Dogs: Whenever this creature attacks, it gets +2/+0 until end of turn.
// When this creature dies, target player loses life equal to its power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MORTIS_DOGS,
        "Mortis Dogs",
        "{3}{B}",
        &["Phyrexian", "Dog"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached_self()),
            vec![],
            Effect::pump_self(2, 0),
        )
        .with_text("Whenever this creature attacks, it gets +2/+0 until end of turn."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::player()],
            // Rule 608.2h: its power as it last existed.
            Effect::LoseLife {
                player: PlayerRef::Target(0),
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                },
            },
        )
        .with_text("When this creature dies, target player loses life equal to its power."),
    )
}
