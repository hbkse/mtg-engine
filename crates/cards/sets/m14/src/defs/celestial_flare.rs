use crate::ids::CELESTIAL_FLARE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Celestial Flare: Target player sacrifices an attacking or blocking creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CELESTIAL_FLARE, "Celestial Flare", "{W}{W}").spell(
        vec![TargetSpec::player()],
        Effect::PlayerSacrifices {
            player: PlayerRef::Target(0),
            filter: ObjectFilter::creature().in_combat(),
            count: Amount::Fixed(1),
        },
    )
}
