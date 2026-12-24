use crate::helpers::*;
use crate::ids::SCARRING_MEMORIES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Scarring Memories: You may cast this spell as though it had flash if you control an attacking legendary creature.
// Target opponent sacrifices a creature of their choice, discards a card, and loses 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SCARRING_MEMORIES, "Scarring Memories", "{3}{B}")
        .with_subtypes(&["Lesson"])
        .with_ability(Ability::FlashIf(control_at_least(
            creatures_you_control()
                .supertype(Supertype::Legendary)
                .attacking(),
            1,
        )))
        .spell(
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::PlayerSacrifices {
                    player: PlayerRef::Target(0),
                    filter: ObjectFilter::creature(),
                    count: Amount::Fixed(1),
                },
                discard_for(1, PlayerRef::Target(0)),
                lose(3, PlayerRef::Target(0)),
            ]),
        )
}
