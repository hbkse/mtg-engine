use crate::ids::URBORG_JUSTICE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Urborg Justice: Target opponent sacrifices a creature of their choice for each creature put into your graveyard from the battlefield this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(URBORG_JUSTICE, "Urborg Justice", "{B}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::PlayerSacrifices {
            player: PlayerRef::Target(0),
            filter: ObjectFilter::creature(),
            count: Amount::count_this_turn(EventFilter::dies(ObjectFilter::creature().you_own())),
        },
    )
}
