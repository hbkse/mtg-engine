use crate::helpers::*;
use crate::ids::SHARD_OF_THE_VOID_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Shard of the Void Dragon: Flying
// Spear of the Void Dragon — Whenever this creature attacks, each opponent sacrifices a nonland permanent of their choice.
// Matter Absorption — Whenever an artifact is put into a graveyard from the battlefield or is put into exile from the battlefield, put two +1/+1 counters on this creature.
pub fn card() -> CardDefinition {
    let artifact = || ObjectFilter::permanent().with_type(CardType::Artifact);
    CardDefinition::creature(
        SHARD_OF_THE_VOID_DRAGON,
        "Shard of the Void Dragon",
        "{4}{B}{B}{B}",
        &["C'tan"],
        7,
        7,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::EachOpponent,
                filter: nonland_permanent(),
                count: Amount::Fixed(1),
            },
        )
        .with_text("Spear of the Void Dragon — Whenever this creature attacks, each opponent sacrifices a nonland permanent of their choice."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::On(EventFilter::leaves_battlefield(artifact()).to(FilterZone::Graveyard)),
                Trigger::On(EventFilter::leaves_battlefield(artifact()).to(FilterZone::Exile)),
            ]),
            vec![],
            plus_one(Objects::This, 2),
        )
        .with_text("Matter Absorption — Whenever an artifact is put into a graveyard from the battlefield or is put into exile from the battlefield, put two +1/+1 counters on this creature."),
    )
}
