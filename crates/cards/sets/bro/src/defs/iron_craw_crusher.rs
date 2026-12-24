use crate::ids::IRON_CRAW_CRUSHER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Iron-Craw Crusher: Prototype {2}{G}{G} — 2/5 (You may cast this spell with different mana cost, color, and size. It keeps its abilities and types.)
// Whenever this creature attacks, target attacking creature gets +X/+0 until end of turn, where X is this creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IRON_CRAW_CRUSHER,
        "Iron-Craw Crusher",
        "{7}",
        &["Wurm"],
        4,
        6,
    )
    .also_type(CardType::Artifact)
    .with_prototype("{2}{G}{G}", 2, 5)
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(ObjectFilter::creature().attacking())],
            // Rule 608.2h: its power as the ability resolves.
            Effect::Pump {
                what: Objects::Target(0),
                power: Amount::at_least_zero(Amount::Quantity { of: Objects::This, what: Quantity::Power }),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("Whenever this creature attacks, target attacking creature gets +X/+0 until end of turn, where X is this creature's power."),
    )
}
