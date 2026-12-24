use crate::helpers::*;
use crate::ids::NECRON_OVERLORD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Necron Overlord: Relentless March — {X}, {T}, Tap X untapped artifacts you control: Target opponent loses X life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NECRON_OVERLORD,
        "Necron Overlord",
        "{2}{B}{B}",
        &["Necron", "Noble"],
        2,
        5,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![
                mana("{X}"),
                Cost::Tap,
                Cost::TapXMatching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control(),
                ),
            ],
            vec![TargetSpec::opponent()],
            Effect::LoseLife {
                player: PlayerRef::Target(0),
                amount: Amount::X,
            },
        )
        .with_text("Relentless March — {X}, {T}, Tap X untapped artifacts you control: Target opponent loses X life."),
    )
}
