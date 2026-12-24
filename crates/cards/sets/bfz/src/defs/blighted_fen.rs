use crate::helpers::*;
use crate::ids::BLIGHTED_FEN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::mana::ManaType::Colorless;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Blighted Fen: {T}: Add {C}.
// {4}{B}, {T}, Sacrifice this land: Target opponent sacrifices a creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::land(BLIGHTED_FEN, "Blighted Fen")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{4}{B}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::opponent()],
                Effect::PlayerSacrifices {
                    player: PlayerRef::Target(0),
                    filter: ObjectFilter::creature(),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("{4}{B}, {T}, Sacrifice this land: Target opponent sacrifices a creature of their choice."),
        )
}
